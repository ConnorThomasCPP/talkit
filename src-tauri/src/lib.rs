mod commands;
mod config;
mod hotkey;
mod indicator;
mod notifier;
mod sidecar;
mod typer;

use std::sync::Arc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let sidecar_manager = Arc::new(sidecar::SidecarManager::new());

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .manage(sidecar_manager.clone())
        .setup(move |app| {
            // Ensure config directory exists
            let config_dir = config::config_dir();
            std::fs::create_dir_all(&config_dir).ok();

            // Start the Python sidecar
            if let Err(e) = sidecar_manager.start(app.handle()) {
                eprintln!("Failed to start sidecar: {}", e);
            }

            if let Err(e) = indicator::setup(app.handle()) {
                eprintln!("Failed to setup recording indicator: {}", e);
            }

            if let Err(e) = hotkey::register_hotkey(app.handle(), sidecar_manager.clone()) {
                eprintln!("Failed to register hotkey: {}", e);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::set_api_key,
            commands::get_snippets,
            commands::save_snippets,
            commands::get_dictionary,
            commands::save_dictionary,
            commands::get_contexts,
            commands::save_contexts,
            commands::start_recording,
            commands::stop_recording,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Talkit");
}

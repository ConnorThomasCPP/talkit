use crate::config;
use crate::sidecar::SidecarManager;
use crate::typer;
use serde::Serialize;
use std::sync::Arc;
use tauri::State;

#[derive(Serialize)]
pub struct SettingsResponse {
    hotkey: String,
    mode: String,
    mic_device: String,
    smart_formatting: bool,
    forced_context_mode: String,
    api_key: String,
    api_key_set: bool,
}

#[tauri::command]
pub fn get_settings() -> SettingsResponse {
    let settings = config::load_settings();
    let api_key = settings.api_key.trim().to_string();
    let api_key_set = !api_key.is_empty();
    SettingsResponse {
        hotkey: settings.hotkey,
        mode: settings.mode,
        mic_device: settings.mic_device,
        smart_formatting: settings.smart_formatting,
        forced_context_mode: settings.forced_context_mode,
        api_key,
        api_key_set,
    }
}

#[tauri::command]
pub fn save_settings(mut settings: config::Settings) -> Result<(), String> {
    // Preserve existing API key if frontend does not send one.
    if settings.api_key.trim().is_empty() {
        if let Some(existing_key) = config::get_api_key() {
            settings.api_key = existing_key;
        }
    }
    config::save_settings(&settings)
}

#[tauri::command]
pub fn set_api_key(key: String) -> Result<(), String> {
    config::set_api_key(&key)
}

#[tauri::command]
pub fn get_snippets() -> Vec<config::Snippet> {
    config::load_snippets()
}

#[tauri::command]
pub fn save_snippets(snippets: Vec<config::Snippet>) -> Result<(), String> {
    config::save_snippets(&snippets)
}

#[tauri::command]
pub fn get_dictionary() -> Vec<config::Correction> {
    config::load_dictionary()
}

#[tauri::command]
pub fn save_dictionary(corrections: Vec<config::Correction>) -> Result<(), String> {
    config::save_dictionary(&corrections)
}

#[tauri::command]
pub fn get_contexts() -> Vec<config::ContextRule> {
    config::load_contexts()
}

#[tauri::command]
pub fn save_contexts(rules: Vec<config::ContextRule>) -> Result<(), String> {
    config::save_contexts(&rules)
}

#[tauri::command]
pub fn start_recording(sidecar: State<'_, Arc<SidecarManager>>) -> Result<(), String> {
    sidecar.send_start_recording()
}

#[tauri::command]
pub fn stop_recording(sidecar: State<'_, Arc<SidecarManager>>) -> Result<String, String> {
    let text = sidecar.send_stop_recording("manual")?;

    // Type the formatted text into the active window
    typer::type_text(&text)?;

    Ok(text)
}

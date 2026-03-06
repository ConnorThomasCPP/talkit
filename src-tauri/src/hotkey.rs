use std::sync::{Arc, Mutex};

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutEvent, ShortcutState};
#[cfg(not(target_os = "macos"))]
use tauri_plugin_global_shortcut::{Code, Shortcut};

use crate::{config, notifier, sidecar::SidecarManager, typer};
#[cfg(target_os = "macos")]
use core_foundation::runloop::CFRunLoop;
#[cfg(target_os = "macos")]
use core_graphics::event::{
    CallbackResult, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions,
    CGEventTapPlacement, CGEventType,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum HotkeyMode {
    PushToTalk,
    Toggle,
}

#[derive(Default)]
struct ControlState {
    control_down: bool,
    recording: bool,
}

pub fn register_hotkey(app: &AppHandle, sidecar: Arc<SidecarManager>) -> Result<(), String> {
    let settings = config::load_settings();
    let mode = parse_mode(&settings.mode);
    let hotkey = settings.hotkey.trim();

    if is_control_only(hotkey) {
        register_control_hotkey(app, mode, sidecar)
    } else {
        register_combo_hotkey(app, hotkey, mode, sidecar)
    }
}

#[cfg(target_os = "macos")]
fn register_control_hotkey(
    app: &AppHandle,
    mode: HotkeyMode,
    sidecar: Arc<SidecarManager>,
) -> Result<(), String> {
    let control_state = Arc::new(Mutex::new(ControlState::default()));
    let app = app.clone();
    std::thread::spawn(move || {
        let app_handle = app.clone();
        let sidecar = sidecar.clone();
        let state = control_state.clone();

        let tap_result = CGEventTap::with_enabled(
            CGEventTapLocation::HID,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            vec![CGEventType::FlagsChanged],
            move |_proxy, _etype, event| {
                let control_down = event.get_flags().contains(CGEventFlags::CGEventFlagControl);
                handle_control_flag_change(&app_handle, mode, control_down, &sidecar, &state);
                CallbackResult::Keep
            },
            || CFRunLoop::run_current(),
        );

        if tap_result.is_err() {
            eprintln!("Failed to start macOS control key event tap (check Accessibility permission).");
        }
    });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn register_control_hotkey(
    app: &AppHandle,
    mode: HotkeyMode,
    sidecar: Arc<SidecarManager>,
) -> Result<(), String> {
    let control_state = Arc::new(Mutex::new(ControlState::default()));
    let left = Shortcut::new(None, Code::ControlLeft);
    let right = Shortcut::new(None, Code::ControlRight);
    app.global_shortcut()
        .on_shortcuts([left, right], move |app, shortcut, event: ShortcutEvent| {
            handle_control_event_non_macos(
                app,
                shortcut.key,
                event.state,
                mode,
                &sidecar,
                &control_state,
            );
        })
        .map_err(|e| format!("Failed to register control hotkey: {}", e))
}

fn register_combo_hotkey(
    app: &AppHandle,
    hotkey: &str,
    mode: HotkeyMode,
    sidecar: Arc<SidecarManager>,
) -> Result<(), String> {
    let shortcut = normalize_hotkey(hotkey);
    let is_recording = Arc::new(Mutex::new(false));

    app.global_shortcut()
        .on_shortcut(shortcut.as_str(), move |app, _shortcut, event: ShortcutEvent| {
            match mode {
                HotkeyMode::PushToTalk => {
                    handle_push_to_talk_shortcut(app, event.state, &sidecar, &is_recording)
                }
                HotkeyMode::Toggle => {
                    handle_toggle_shortcut(app, event.state, &sidecar, &is_recording)
                }
            }
        })
        .map_err(|e| format!("Failed to register global shortcut: {}", e))
}

#[cfg(target_os = "macos")]
fn handle_control_flag_change(
    app: &AppHandle,
    mode: HotkeyMode,
    control_down: bool,
    sidecar: &Arc<SidecarManager>,
    control_state: &Arc<Mutex<ControlState>>,
) {
    let mut st = match control_state.lock() {
        Ok(st) => st,
        Err(_) => return,
    };

    if st.control_down == control_down {
        return;
    }
    st.control_down = control_down;

    if control_down {
        match mode {
            HotkeyMode::PushToTalk => {
                if !st.recording && sidecar.send_start_recording().is_ok() {
                    st.recording = true;
                    notifier::indicate_start(app);
                }
            }
            HotkeyMode::Toggle => {
                if st.recording {
                    st.recording = false;
                    notifier::indicate_stop(app);
                    let sidecar = Arc::clone(sidecar);
                    std::thread::spawn(move || stop_and_type(&sidecar));
                } else if sidecar.send_start_recording().is_ok() {
                    st.recording = true;
                    notifier::indicate_start(app);
                }
            }
        }
    } else if mode == HotkeyMode::PushToTalk && st.recording {
        st.recording = false;
        notifier::indicate_stop(app);
        let sidecar = Arc::clone(sidecar);
        std::thread::spawn(move || stop_and_type(&sidecar));
    }
}

#[cfg(not(target_os = "macos"))]
fn handle_control_event_non_macos(
    app: &AppHandle,
    key: Code,
    state: ShortcutState,
    mode: HotkeyMode,
    sidecar: &Arc<SidecarManager>,
    control_state: &Arc<Mutex<ControlState>>,
) {
    if !matches!(key, Code::ControlLeft | Code::ControlRight) {
        return;
    }

    let mut st = match control_state.lock() {
        Ok(st) => st,
        Err(_) => return,
    };

    match state {
        ShortcutState::Pressed => {
            let first_press = !st.control_down;
            st.control_down = true;
            if !first_press {
                return;
            }

            match mode {
                HotkeyMode::PushToTalk => {
                    if !st.recording && sidecar.send_start_recording().is_ok() {
                        st.recording = true;
                        notifier::indicate_start(app);
                    }
                }
                HotkeyMode::Toggle => {
                    if st.recording {
                        st.recording = false;
                        notifier::indicate_stop(app);
                        let sidecar = Arc::clone(sidecar);
                        std::thread::spawn(move || stop_and_type(&sidecar));
                    } else if sidecar.send_start_recording().is_ok() {
                        st.recording = true;
                        notifier::indicate_start(app);
                    }
                }
            }
        }
        ShortcutState::Released => {
            st.control_down = false;
            if mode == HotkeyMode::PushToTalk && st.recording {
                st.recording = false;
                notifier::indicate_stop(app);
                let sidecar = Arc::clone(sidecar);
                std::thread::spawn(move || stop_and_type(&sidecar));
            }
        }
    }
}

fn handle_push_to_talk_shortcut(
    app: &AppHandle,
    state: ShortcutState,
    sidecar: &Arc<SidecarManager>,
    is_recording: &Arc<Mutex<bool>>,
) {
    match state {
        ShortcutState::Pressed => {
            if let Ok(mut active) = is_recording.lock() {
                if !*active && sidecar.send_start_recording().is_ok() {
                    notifier::indicate_start(app);
                    *active = true;
                }
            }
        }
        ShortcutState::Released => {
            if let Ok(mut active) = is_recording.lock() {
                if *active {
                    *active = false;
                    notifier::indicate_stop(app);
                    let sidecar = Arc::clone(sidecar);
                    std::thread::spawn(move || stop_and_type(&sidecar));
                }
            }
        }
    }
}

fn handle_toggle_shortcut(
    app: &AppHandle,
    state: ShortcutState,
    sidecar: &Arc<SidecarManager>,
    is_recording: &Arc<Mutex<bool>>,
) {
    if state != ShortcutState::Pressed {
        return;
    }

    if let Ok(mut active) = is_recording.lock() {
        if *active {
            *active = false;
            notifier::indicate_stop(app);
            let sidecar = Arc::clone(sidecar);
            std::thread::spawn(move || stop_and_type(&sidecar));
        } else if sidecar.send_start_recording().is_ok() {
            *active = true;
            notifier::indicate_start(app);
        }
    }
}

fn stop_and_type(sidecar: &Arc<SidecarManager>) {
    match sidecar.send_stop_recording("manual") {
        Ok(text) => {
            if let Err(e) = typer::type_text(&text) {
                eprintln!("Failed to type transcript into active app: {}", e);
            }
        }
        Err(e) => {
            eprintln!("Failed to transcribe/format recording: {}", e);
        }
    }
}

fn parse_mode(mode: &str) -> HotkeyMode {
    if mode == "toggle" {
        HotkeyMode::Toggle
    } else {
        HotkeyMode::PushToTalk
    }
}

fn is_control_only(hotkey: &str) -> bool {
    matches!(hotkey, "Control" | "Ctrl" | "control" | "ctrl")
}

fn normalize_hotkey(hotkey: &str) -> String {
    let hotkey = hotkey.trim();
    if hotkey.is_empty() {
        return "Ctrl+Space".into();
    }

    hotkey.replace("Control", "Ctrl").replace("CMD", "Meta")
}

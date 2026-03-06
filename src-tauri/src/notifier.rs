use std::process::Command;
use tauri::AppHandle;

use crate::indicator;

pub fn indicate_start(app: &AppHandle) {
    play_beep(true);
    indicator::show(app);
}

pub fn indicate_stop(app: &AppHandle) {
    play_beep(false);
    indicator::hide(app);
}

#[cfg(target_os = "macos")]
fn play_beep(start: bool) {
    let count = if start { "1" } else { "1" };
    let _ = Command::new("osascript")
        .args(["-e", &format!("beep {}", count)])
        .spawn();
}

#[cfg(target_os = "windows")]
fn play_beep(start: bool) {
    let (freq, duration) = if start { (980, 140) } else { (980, 140) };
    let script = format!("[console]::beep({}, {})", freq, duration);
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .spawn();
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn play_beep(_start: bool) {}

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Position, WebviewUrl, WebviewWindowBuilder};

const INDICATOR_LABEL: &str = "recording-indicator";
const WIDTH: f64 = 220.0;
const HEIGHT: f64 = 88.0;
const MARGIN: f64 = 18.0;

pub fn setup(app: &AppHandle) -> Result<(), String> {
    create_if_missing(app)?;
    hide(app);
    Ok(())
}

pub fn show(app: &AppHandle) {
    if create_if_missing(app).is_err() {
        return;
    }

    if let Some(window) = app.get_webview_window(INDICATOR_LABEL) {
        let _ = window.show();
    }
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(INDICATOR_LABEL) {
        let _ = window.hide();
    }
}

fn create_if_missing(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window(INDICATOR_LABEL).is_some() {
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, INDICATOR_LABEL, WebviewUrl::App("recording-indicator.html".into()))
        .title("Talkit Recording Indicator")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .visible(false)
        .skip_taskbar(true)
        .focused(false)
        .build()
        .map_err(|e| format!("Failed to create recording indicator: {}", e))?;

    if let Ok(Some(monitor)) = app.primary_monitor() {
        let size = monitor.size();
        let x = (size.width as f64 - WIDTH - MARGIN).max(0.0) as i32;
        let y = (size.height as f64 - HEIGHT - MARGIN).max(0.0) as i32;
        let _ = window.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    }

    let _ = window.set_size(PhysicalSize::new(WIDTH, HEIGHT));
    let _ = window.set_ignore_cursor_events(true);
    Ok(())
}

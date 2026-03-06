use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_shell::process::CommandChild;
use tauri_plugin_shell::ShellExt;

use crate::config;

#[derive(Serialize)]
struct SidecarCommand {
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mic_device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    snippets: Option<std::collections::HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    corrections: Option<std::collections::HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    smart_formatting: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<SidecarContext>,
}

#[derive(Serialize)]
struct SidecarContext {
    app_name: String,
    style: String,
    instructions: String,
}

#[derive(Deserialize, Debug)]
pub struct SidecarResponse {
    pub status: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

pub struct SidecarManager {
    child: Mutex<Option<CommandChild>>,
    response_rx: Mutex<Option<std::sync::mpsc::Receiver<SidecarResponse>>>,
}

impl SidecarManager {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
            response_rx: Mutex::new(None),
        }
    }

    pub fn start(&self, app: &AppHandle) -> Result<(), String> {
        let shell = app.shell();
        let sidecar = shell
            .sidecar("talkit-sidecar")
            .map_err(|e| format!("Failed to create sidecar command: {}", e))?;

        let (mut rx, child) = sidecar
            .spawn()
            .map_err(|e| format!("Failed to spawn sidecar: {}", e))?;

        // Channel for parsed responses
        let (tx, response_rx) = std::sync::mpsc::channel::<SidecarResponse>();

        // Spawn async task to read sidecar stdout
        tauri::async_runtime::spawn(async move {
            use tauri_plugin_shell::process::CommandEvent;
            while let Some(event) = rx.recv().await {
                match event {
                    CommandEvent::Stdout(line) => {
                        let line_str = String::from_utf8_lossy(&line);
                        if let Ok(response) = serde_json::from_str::<SidecarResponse>(&line_str) {
                            let _ = tx.send(response);
                        }
                    }
                    CommandEvent::Stderr(line) => {
                        eprintln!("Sidecar stderr: {}", String::from_utf8_lossy(&line));
                    }
                    CommandEvent::Terminated(_) => {
                        eprintln!("Sidecar process terminated");
                        break;
                    }
                    _ => {}
                }
            }
        });

        *self.child.lock().unwrap() = Some(child);
        *self.response_rx.lock().unwrap() = Some(response_rx);

        // Wait for ready signal
        self.wait_for_response(std::time::Duration::from_secs(20))?;

        Ok(())
    }

    pub fn send_start_recording(&self) -> Result<(), String> {
        let settings = config::load_settings();
        let cmd = SidecarCommand {
            action: "start_recording".into(),
            mic_device: Some(settings.mic_device),
            api_key: None,
            snippets: None,
            corrections: None,
            smart_formatting: None,
            context: None,
        };
        self.send_command(&cmd)?;

        let response = self.wait_for_response(std::time::Duration::from_secs(5))?;
        if response.status == "recording_started" {
            Ok(())
        } else {
            Err(response
                .message
                .unwrap_or_else(|| format!("Unexpected sidecar status: {}", response.status)))
        }
    }

    pub fn send_stop_recording(&self, app_name: &str) -> Result<String, String> {
        let api_key = config::get_api_key().ok_or("No API key set")?;
        let snippets_list = config::load_snippets();
        let corrections_list = config::load_dictionary();
        let settings = config::load_settings();

        // Build snippets map
        let mut snippets_map = std::collections::HashMap::new();
        for s in &snippets_list {
            snippets_map.insert(s.trigger.clone(), s.expansion.clone());
        }

        // Build corrections map
        let mut corrections_map = std::collections::HashMap::new();
        for c in &corrections_list {
            corrections_map.insert(c.from.clone(), c.to.clone());
        }

        // Use explicitly selected mode from settings (no active-app routing).
        let style = normalize_style(&settings.forced_context_mode);
        let instructions = String::new();

        let cmd = SidecarCommand {
            action: "stop_recording".into(),
            mic_device: None,
            api_key: Some(api_key),
            snippets: Some(snippets_map),
            corrections: Some(corrections_map),
            smart_formatting: Some(settings.smart_formatting),
            context: Some(SidecarContext {
                app_name: app_name.to_string(),
                style,
                instructions,
            }),
        };

        self.send_command(&cmd)?;

        // Wait for transcription result (up to 30 seconds)
        let response = self.wait_for_response(std::time::Duration::from_secs(30))?;
        if response.status == "transcription_complete" {
            response.text.ok_or_else(|| {
                response
                    .message
                    .unwrap_or_else(|| "No text in response".into())
            })
        } else {
            Err(response
                .message
                .unwrap_or_else(|| format!("Unexpected sidecar status: {}", response.status)))
        }
    }

    fn send_command(&self, cmd: &SidecarCommand) -> Result<(), String> {
        let json = serde_json::to_string(cmd).map_err(|e| e.to_string())?;
        let mut child = self.child.lock().unwrap();
        if let Some(ref mut child) = *child {
            child
                .write((json + "\n").as_bytes())
                .map_err(|e| format!("Failed to write to sidecar: {}", e))
        } else {
            Err("Sidecar not running".into())
        }
    }

    fn wait_for_response(
        &self,
        timeout: std::time::Duration,
    ) -> Result<SidecarResponse, String> {
        let rx = self.response_rx.lock().unwrap();
        if let Some(ref rx) = *rx {
            rx.recv_timeout(timeout)
                .map_err(|e| format!("Timeout waiting for sidecar response: {}", e))
        } else {
            Err("No response channel".into())
        }
    }
}

fn normalize_style(style: &str) -> String {
    match style.to_lowercase().as_str() {
        "email" | "formal_email" | "casual_email" => "email".into(),
        "ticket_update" => "ticket_update".into(),
        "generic" | "notes" | "casual_chat" | "code_comment" | "custom" => "generic".into(),
        _ => "generic".into(),
    }
}

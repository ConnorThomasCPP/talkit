use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("talkit")
}

fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

fn snippets_path() -> PathBuf {
    config_dir().join("snippets.json")
}

fn dictionary_path() -> PathBuf {
    config_dir().join("dictionary.json")
}

fn contexts_path() -> PathBuf {
    config_dir().join("contexts.json")
}

// --- Settings ---

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub hotkey: String,
    pub mode: String,
    pub mic_device: String,
    #[serde(default)]
    pub smart_formatting: bool,
    #[serde(default = "default_forced_context_mode")]
    pub forced_context_mode: String,
    #[serde(default)]
    pub api_key: String,
}

fn default_forced_context_mode() -> String {
    "generic".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: "Ctrl".into(),
            mode: "push_to_talk".into(),
            mic_device: "default".into(),
            smart_formatting: false,
            forced_context_mode: default_forced_context_mode(),
            api_key: String::new(),
        }
    }
}

pub fn load_settings() -> Settings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    fs::write(settings_path(), json).map_err(|e| e.to_string())
}

// --- API Key (Settings JSON) ---

pub fn get_api_key() -> Option<String> {
    let key = load_settings().api_key;
    let trimmed = key.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn set_api_key(key: &str) -> Result<(), String> {
    let mut settings = load_settings();
    settings.api_key = key.trim().to_string();
    save_settings(&settings)
}

// --- Snippets ---

#[derive(Serialize, Deserialize, Clone)]
pub struct Snippet {
    pub trigger: String,
    pub expansion: String,
}

pub fn load_snippets() -> Vec<Snippet> {
    fs::read_to_string(snippets_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_snippets(snippets: &[Snippet]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(snippets).map_err(|e| e.to_string())?;
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    fs::write(snippets_path(), json).map_err(|e| e.to_string())
}

// --- Dictionary ---

#[derive(Serialize, Deserialize, Clone)]
pub struct Correction {
    pub from: String,
    pub to: String,
}

pub fn load_dictionary() -> Vec<Correction> {
    fs::read_to_string(dictionary_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_dictionary(corrections: &[Correction]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(corrections).map_err(|e| e.to_string())?;
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    fs::write(dictionary_path(), json).map_err(|e| e.to_string())
}

// --- Contexts ---

#[derive(Serialize, Deserialize, Clone)]
pub struct ContextRule {
    pub app_pattern: String,
    pub style: String,
    pub instructions: String,
}

pub fn load_contexts() -> Vec<ContextRule> {
    fs::read_to_string(contexts_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_contexts(rules: &[ContextRule]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(rules).map_err(|e| e.to_string())?;
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    fs::write(contexts_path(), json).map_err(|e| e.to_string())
}

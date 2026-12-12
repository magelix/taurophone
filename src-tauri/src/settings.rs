use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyMode {
    DoubleTapSuper,
    DoubleTapCtrl,
    DoubleTapShift,
    KeyCombination,
}

impl Default for HotkeyMode {
    fn default() -> Self {
        HotkeyMode::KeyCombination
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionMode {
    #[default]
    File,
    RealtimeTurn,
    RealtimeLive,
}

/// Where the recording is transcribed.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionProvider {
    #[default]
    #[serde(rename = "openai")]
    OpenAi,
    /// A server with the OpenAI transcriptions endpoint, for example a local model.
    LocalServer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Replacement {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub api_key: String,
    pub hotkey: String,
    pub hotkey_mode: HotkeyMode,
    pub language: String,
    pub microphone: String,
    #[serde(default = "default_restore_clipboard")]
    pub restore_clipboard: bool,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub replacements: Vec<Replacement>,
    #[serde(default)]
    pub transcription_mode: TranscriptionMode,
    #[serde(default)]
    pub transcription_provider: TranscriptionProvider,
    #[serde(default)]
    pub local_server_url: String,
}

fn default_restore_clipboard() -> bool {
    true
}

impl AppSettings {
    /// The API only knows the language, not regional variants like de-CH.
    pub fn api_language(&self) -> &str {
        self.language.split('-').next().unwrap_or(&self.language)
    }

    pub fn uses_swiss_spelling(&self) -> bool {
        self.language == "de-CH"
    }

    pub fn uses_local_server(&self) -> bool {
        self.transcription_provider == TranscriptionProvider::LocalServer
    }

    /// The local server only gets the file, so no audio goes to OpenAI.
    pub fn uses_realtime(&self) -> bool {
        !self.uses_local_server() && self.transcription_mode != TranscriptionMode::File
    }

    pub fn needs_api_key(&self) -> bool {
        !self.uses_local_server()
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            hotkey: default_hotkey().to_string(),
            hotkey_mode: HotkeyMode::KeyCombination,
            language: "de".to_string(),
            microphone: "default".to_string(),
            restore_clipboard: default_restore_clipboard(),
            keywords: Vec::new(),
            replacements: Vec::new(),
            transcription_mode: TranscriptionMode::default(),
            transcription_provider: TranscriptionProvider::default(),
            local_server_url: String::new(),
        }
    }
}

/// Returns the platform-appropriate default hotkey.
/// macOS uses Cmd (Super), Linux uses Ctrl.
pub fn default_hotkey() -> &'static str {
    if cfg!(target_os = "macos") {
        "Super+Shift+Space"
    } else {
        "Ctrl+Shift+Space"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub text: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TranscriptionHistory {
    pub entries: Vec<HistoryEntry>,
    #[serde(default)]
    pub next_id: u64,
}

impl TranscriptionHistory {
    pub fn add_entry(&mut self, text: String) {
        let entry = HistoryEntry {
            id: self.next_id,
            text,
            timestamp: Utc::now(),
        };
        self.next_id += 1;
        self.entries.insert(0, entry);
        // Keep only last 20 entries
        if self.entries.len() > 20 {
            self.entries.truncate(20);
        }
    }
}

fn config_dir() -> PathBuf {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("taurophone");

    fs::create_dir_all(&config_dir).ok();
    config_dir
}

fn config_path() -> PathBuf {
    config_dir().join("settings.json")
}

fn history_path() -> PathBuf {
    config_dir().join("history.json")
}

fn failed_recording_path() -> PathBuf {
    config_dir().join("failed_recording.wav")
}

pub fn load_settings() -> AppSettings {
    let path = config_path();

    if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        AppSettings::default()
    }
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = config_path();
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

pub fn load_history() -> TranscriptionHistory {
    let path = history_path();

    if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        TranscriptionHistory::default()
    }
}

pub fn save_history(history: &TranscriptionHistory) -> Result<(), String> {
    let path = history_path();
    let content = serde_json::to_string_pretty(history).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

/// Keeps a recording that could not be transcribed, so it can be retried.
pub fn save_failed_recording(audio_data: &[u8]) -> Result<(), String> {
    fs::write(failed_recording_path(), audio_data).map_err(|e| e.to_string())
}

pub fn load_failed_recording() -> Option<Vec<u8>> {
    fs::read(failed_recording_path()).ok()
}

pub fn has_failed_recording() -> bool {
    failed_recording_path().exists()
}

pub fn delete_failed_recording() -> Result<(), String> {
    fs::remove_file(failed_recording_path()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_hotkey_on_linux() {
        // On the current build platform (Linux), the default should use Ctrl
        #[cfg(target_os = "linux")]
        assert_eq!(default_hotkey(), "Ctrl+Shift+Space");

        #[cfg(target_os = "macos")]
        assert_eq!(default_hotkey(), "Super+Shift+Space");
    }

    #[test]
    fn test_default_settings_hotkey_matches_platform() {
        let settings = AppSettings::default();
        assert_eq!(settings.hotkey, default_hotkey());
        assert_eq!(settings.hotkey_mode, HotkeyMode::KeyCombination);
    }

    #[test]
    fn test_swiss_german_uses_german_for_the_api() {
        let settings = AppSettings {
            language: "de-CH".to_string(),
            ..AppSettings::default()
        };
        assert_eq!(settings.api_language(), "de");
        assert!(settings.uses_swiss_spelling());

        let settings = AppSettings::default();
        assert_eq!(settings.api_language(), "de");
        assert!(!settings.uses_swiss_spelling());
    }

    #[test]
    fn test_history_add_entry() {
        let mut history = TranscriptionHistory::default();
        assert_eq!(history.entries.len(), 0);
        assert_eq!(history.next_id, 0);

        history.add_entry("Hello".to_string());
        assert_eq!(history.entries.len(), 1);
        assert_eq!(history.entries[0].text, "Hello");
        assert_eq!(history.entries[0].id, 0);
        assert_eq!(history.next_id, 1);
    }

    #[test]
    fn test_history_truncates_at_20() {
        let mut history = TranscriptionHistory::default();
        for i in 0..25 {
            history.add_entry(format!("Entry {}", i));
        }
        assert_eq!(history.entries.len(), 20);
        // Most recent entry should be first
        assert_eq!(history.entries[0].text, "Entry 24");
        assert_eq!(history.next_id, 25);
    }

    #[test]
    fn test_history_newest_first() {
        let mut history = TranscriptionHistory::default();
        history.add_entry("First".to_string());
        history.add_entry("Second".to_string());
        assert_eq!(history.entries[0].text, "Second");
        assert_eq!(history.entries[1].text, "First");
    }

    #[test]
    fn test_hotkey_mode_serialization() {
        let mode = HotkeyMode::DoubleTapSuper;
        let json = serde_json::to_string(&mode).unwrap();
        assert_eq!(json, "\"double_tap_super\"");

        let deserialized: HotkeyMode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, HotkeyMode::DoubleTapSuper);
    }

    #[test]
    fn test_settings_roundtrip_serialization() {
        let settings = AppSettings {
            api_key: "test-key".to_string(),
            hotkey: "Ctrl+Shift+Space".to_string(),
            hotkey_mode: HotkeyMode::DoubleTapCtrl,
            language: "en".to_string(),
            microphone: "default".to_string(),
            restore_clipboard: false,
            keywords: vec!["Taurophone".to_string()],
            replacements: vec![Replacement {
                from: "Taurophon".to_string(),
                to: "Taurophone".to_string(),
            }],
            transcription_mode: TranscriptionMode::RealtimeLive,
            transcription_provider: TranscriptionProvider::LocalServer,
            local_server_url: "http://localhost:8080".to_string(),
        };

        let json = serde_json::to_string(&settings).unwrap();
        let deserialized: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.api_key, "test-key");
        assert_eq!(deserialized.hotkey_mode, HotkeyMode::DoubleTapCtrl);
        assert_eq!(deserialized.language, "en");
        assert!(!deserialized.restore_clipboard);
        assert_eq!(deserialized.keywords, vec!["Taurophone".to_string()]);
        assert_eq!(deserialized.replacements, settings.replacements);
        assert_eq!(deserialized.transcription_mode, TranscriptionMode::RealtimeLive);
        assert_eq!(
            deserialized.transcription_provider,
            TranscriptionProvider::LocalServer
        );
        assert_eq!(deserialized.local_server_url, "http://localhost:8080");
    }

    #[test]
    fn test_settings_without_restore_clipboard_keep_values() {
        let json = r#"{
            "api_key": "test-key",
            "hotkey": "Ctrl+Shift+Space",
            "hotkey_mode": "double_tap_ctrl",
            "language": "en",
            "microphone": "default"
        }"#;

        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.api_key, "test-key");
        assert!(settings.restore_clipboard);
        assert!(settings.keywords.is_empty());
        assert!(settings.replacements.is_empty());
        assert_eq!(settings.transcription_mode, TranscriptionMode::File);
    }

    #[test]
    fn test_settings_without_provider_keep_openai() {
        let json = r#"{
            "api_key": "test-key",
            "hotkey": "Ctrl+Shift+Space",
            "hotkey_mode": "key_combination",
            "language": "de",
            "microphone": "default",
            "restore_clipboard": true,
            "keywords": ["Taurophone"],
            "replacements": [{"from": "Taurophon", "to": "Taurophone"}],
            "transcription_mode": "realtime_turn"
        }"#;

        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.api_key, "test-key");
        assert_eq!(settings.transcription_mode, TranscriptionMode::RealtimeTurn);
        assert_eq!(settings.transcription_provider, TranscriptionProvider::OpenAi);
        assert_eq!(settings.local_server_url, "");
        assert!(!settings.uses_local_server());
        assert!(settings.uses_realtime());
        assert!(settings.needs_api_key());
    }

    #[test]
    fn test_provider_serialization() {
        assert_eq!(
            serde_json::to_string(&TranscriptionProvider::OpenAi).unwrap(),
            "\"openai\""
        );
        assert_eq!(
            serde_json::to_string(&TranscriptionProvider::LocalServer).unwrap(),
            "\"local_server\""
        );
    }

    #[test]
    fn test_local_server_turns_off_realtime_and_api_key() {
        let settings = AppSettings {
            transcription_mode: TranscriptionMode::RealtimeLive,
            transcription_provider: TranscriptionProvider::LocalServer,
            ..AppSettings::default()
        };
        assert!(settings.uses_local_server());
        assert!(!settings.uses_realtime());
        assert!(!settings.needs_api_key());
    }
}

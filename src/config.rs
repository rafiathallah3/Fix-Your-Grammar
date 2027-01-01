use directories::{BaseDirs, ProjectDirs};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_KEYBIND: &str = "Alt+A";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
pub const DEFAULT_OR_MODEL: &str = "google/gemini-2.5-flash";
pub const DEFAULT_OLLAMA_BASE_URL: &str = "http://localhost:11434";
pub const DEFAULT_OLLAMA_MODEL: &str = "qwen3-vl:4b";

pub const GEMINI_MODEL_PRESETS: &[&str] = &[
    "gemini-2.5-flash",
    "gemini-2.5-pro",
    "gemini-2.5-flash-lite",
    "gemini-2.0-flash",
];

pub const OPENROUTER_MODEL_PRESETS: &[&str] = &[
    "google/gemini-2.5-flash",
    "google/gemini-2.5-pro",
    "anthropic/claude-3.5-sonnet",
    "openai/gpt-4o-mini",
    "meta-llama/llama-3.3-70b-instruct",
];

pub const OLLAMA_MODEL_PRESETS: &[&str] = &[
    "qwen3-vl:4b",
    "qwen2.5-coder:7b",
    "qwen3:4b",
    "qwen2.5:7b",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Gemini,
    OpenRouter,
    Ollama,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Gemini, Provider::OpenRouter, Provider::Ollama];

    pub fn preset_models(self) -> &'static [&'static str] {
        match self {
            Provider::Gemini => GEMINI_MODEL_PRESETS,
            Provider::OpenRouter => OPENROUTER_MODEL_PRESETS,
            Provider::Ollama => OLLAMA_MODEL_PRESETS,
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Provider::Gemini => DEFAULT_GEMINI_MODEL,
            Provider::OpenRouter => DEFAULT_OR_MODEL,
            Provider::Ollama => DEFAULT_OLLAMA_MODEL,
        }
    }

    pub fn requires_api_key(self) -> bool {
        !matches!(self, Provider::Ollama)
    }
}

impl fmt::Display for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Provider::Gemini => write!(f, "Google Gemini"),
            Provider::OpenRouter => write!(f, "OpenRouter"),
            Provider::Ollama => write!(f, "Ollama (Local)"),
        }
    }
}

fn default_keybind() -> String {
    DEFAULT_KEYBIND.to_string()
}

fn default_auto_launch() -> bool {
    true
}

fn default_gemini_model() -> String {
    DEFAULT_GEMINI_MODEL.to_string()
}

fn default_or_model() -> String {
    DEFAULT_OR_MODEL.to_string()
}

fn default_ollama_model() -> String {
    DEFAULT_OLLAMA_MODEL.to_string()
}

/// Normalizes a user- or env-supplied Ollama URL (prepends `http://` if scheme omitted and trims trailing slashes).
pub fn normalize_ollama_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return DEFAULT_OLLAMA_BASE_URL.to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreference {
    #[default]
    Auto,
    RemSky,
    GlacialSky,
    DarkSlate,
}

impl ThemePreference {
    pub const ALL: [ThemePreference; 4] = [
        ThemePreference::Auto,
        ThemePreference::RemSky,
        ThemePreference::GlacialSky,
        ThemePreference::DarkSlate,
    ];
}

impl fmt::Display for ThemePreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemePreference::Auto => write!(f, "Auto (Hyprland)"),
            ThemePreference::RemSky => write!(f, "Rem Sky 2.0 (Re:Zero)"),
            ThemePreference::GlacialSky => write!(f, "Glacial Sky Mist"),
            ThemePreference::DarkSlate => write!(f, "Dark Slate"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub gemini_api_key: String,
    #[serde(default = "default_gemini_model")]
    pub gemini_model: String,
    #[serde(default = "default_keybind")]
    pub keybind: String,
    #[serde(default = "default_auto_launch")]
    pub auto_launch: bool,
    #[serde(default)]
    pub provider: Provider,
    #[serde(default)]
    pub or_api_key: String,
    #[serde(default = "default_or_model")]
    pub or_model: String,
    #[serde(default)]
    pub ollama_base_url: String,
    #[serde(default = "default_ollama_model")]
    pub ollama_model: String,
    #[serde(default)]
    pub theme: ThemePreference,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gemini_api_key: String::new(),
            gemini_model: default_gemini_model(),
            keybind: default_keybind(),
            auto_launch: default_auto_launch(),
            provider: Provider::Gemini,
            or_api_key: String::new(),
            or_model: default_or_model(),
            ollama_base_url: String::new(),
            ollama_model: default_ollama_model(),
            theme: ThemePreference::Auto,
        }
    }
}

impl Settings {
    /// Returns the Gemini API key from settings, falling back to the `GOOGLE_API_KEY` env var.
    pub fn effective_gemini_api_key(&self) -> String {
        let trimmed = self.gemini_api_key.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
        std::env::var("GOOGLE_API_KEY")
            .unwrap_or_default()
            .trim()
            .to_string()
    }

    /// Returns the Ollama base URL from settings, falling back to `OLLAMA_HOST` and then `DEFAULT_OLLAMA_BASE_URL`.
    pub fn effective_ollama_base_url(&self) -> String {
        let trimmed = self.ollama_base_url.trim();
        if !trimmed.is_empty() {
            return normalize_ollama_url(trimmed);
        }
        if let Ok(env_host) = std::env::var("OLLAMA_HOST") {
            if !env_host.trim().is_empty() {
                return normalize_ollama_url(&env_host);
            }
        }
        DEFAULT_OLLAMA_BASE_URL.to_string()
    }

    /// Returns the active model for the currently selected provider, falling back to default if blank.
    pub fn active_model(&self) -> &str {
        let m = match self.provider {
            Provider::Gemini => self.gemini_model.trim(),
            Provider::OpenRouter => self.or_model.trim(),
            Provider::Ollama => self.ollama_model.trim(),
        };
        if m.is_empty() {
            self.provider.default_model()
        } else {
            m
        }
    }

    /// Returns the active API key for the currently selected provider.
    pub fn active_api_key(&self) -> String {
        match self.provider {
            Provider::Gemini => self.effective_gemini_api_key(),
            Provider::OpenRouter => self.or_api_key.trim().to_string(),
            Provider::Ollama => String::new(),
        }
    }

    /// Ensures blank fields fall back to sensible defaults before saving.
    pub fn normalize(&mut self) {
        self.gemini_api_key = self.gemini_api_key.trim().to_string();
        self.or_api_key = self.or_api_key.trim().to_string();
        self.gemini_model = self.gemini_model.trim().to_string();
        self.or_model = self.or_model.trim().to_string();
        self.ollama_base_url = self.ollama_base_url.trim().to_string();
        if !self.ollama_base_url.is_empty() {
            self.ollama_base_url = normalize_ollama_url(&self.ollama_base_url);
        }
        self.ollama_model = self.ollama_model.trim().to_string();
        self.keybind = self.keybind.trim().to_string();

        if self.gemini_model.is_empty() {
            self.gemini_model = default_gemini_model();
        }
        if self.or_model.is_empty() {
            self.or_model = default_or_model();
        }
        if self.ollama_model.is_empty() {
            self.ollama_model = default_ollama_model();
        }
        if self.keybind.is_empty() {
            self.keybind = default_keybind();
        }
    }

    pub fn load_from(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(raw) => {
                let mut settings: Settings = serde_json::from_str(&raw).unwrap_or_default();
                settings.normalize();
                settings
            }
            Err(_) => Self::default(),
        }
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut normalized = self.clone();
        normalized.normalize();
        let json = serde_json::to_string_pretty(&normalized)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    /// Loads from the native settings path, migrating from the legacy Electron path if present.
    pub fn load_default() -> (Self, PathBuf) {
        let path = default_settings_path();
        if path.exists() {
            return (Self::load_from(&path), path);
        }

        if let Some(legacy) = legacy_electron_settings_path() {
            if legacy.exists() {
                let settings = Self::load_from(&legacy);
                let _ = settings.save_to(&path);
                return (settings, path);
            }
        }

        let settings = Self::default();
        let _ = settings.save_to(&path);
        (settings, path)
    }
}

pub fn default_settings_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "rafi3", "fix-your-grammar") {
        proj.config_dir().join("settings.json")
    } else {
        PathBuf::from("settings.json")
    }
}

/// Legacy Electron `app.getPath('userData')` location for seamless migration.
pub fn legacy_electron_settings_path() -> Option<PathBuf> {
    let base = BaseDirs::new()?;
    Some(
        base.config_dir()
            .join("Fix Your Grammar")
            .join("settings.json"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn loads_legacy_electron_json_without_gemini_model() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let legacy_json = r#"{
            "geminiApiKey": "gm-key-123",
            "keybind": "Ctrl+Shift+G",
            "autoLaunch": false,
            "provider": "gemini",
            "orApiKey": "or-key-456",
            "orModel": "openai/gpt-4o-mini"
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let loaded = Settings::load_from(&path);
        assert_eq!(loaded.gemini_api_key, "gm-key-123");
        assert_eq!(loaded.gemini_model, DEFAULT_GEMINI_MODEL);
        assert_eq!(loaded.keybind, "Ctrl+Shift+G");
        assert!(!loaded.auto_launch);
        assert_eq!(loaded.provider, Provider::Gemini);
        assert_eq!(loaded.or_api_key, "or-key-456");
        assert_eq!(loaded.or_model, "openai/gpt-4o-mini");
        assert_eq!(loaded.ollama_base_url, "");
        assert_eq!(loaded.ollama_model, DEFAULT_OLLAMA_MODEL);
    }

    #[test]
    fn round_trips_custom_models_for_all_providers() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested").join("settings.json");

        let mut settings = Settings {
            gemini_api_key: "  key-a  ".into(),
            gemini_model: "gemini-2.5-pro".into(),
            keybind: "Alt+G".into(),
            auto_launch: true,
            provider: Provider::OpenRouter,
            or_api_key: "  or-key  ".into(),
            or_model: "anthropic/claude-3.5-sonnet".into(),
            ollama_base_url: " 127.0.0.1:11434/ ".into(),
            ollama_model: " qwen2.5-coder:7b ".into(),
            theme: ThemePreference::RemSky,
        };
        settings.save_to(&path).unwrap();

        let reloaded = Settings::load_from(&path);
        assert_eq!(reloaded.gemini_api_key, "key-a");
        assert_eq!(reloaded.gemini_model, "gemini-2.5-pro");
        assert_eq!(reloaded.or_api_key, "or-key");
        assert_eq!(reloaded.or_model, "anthropic/claude-3.5-sonnet");
        assert_eq!(reloaded.ollama_base_url, "http://127.0.0.1:11434");
        assert_eq!(reloaded.ollama_model, "qwen2.5-coder:7b");
        assert_eq!(reloaded.active_model(), "anthropic/claude-3.5-sonnet");

        settings.provider = Provider::Gemini;
        assert_eq!(settings.active_model(), "gemini-2.5-pro");

        settings.provider = Provider::Ollama;
        assert_eq!(settings.active_model(), "qwen2.5-coder:7b");
        assert!(!settings.provider.requires_api_key());
        assert_eq!(settings.active_api_key(), "");
    }

    #[test]
    fn blank_models_fall_back_to_defaults() {
        let mut s = Settings {
            gemini_model: "   ".into(),
            or_model: "".into(),
            ollama_model: "   ".into(),
            keybind: " ".into(),
            ..Default::default()
        };
        assert_eq!(s.active_model(), DEFAULT_GEMINI_MODEL);
        s.provider = Provider::OpenRouter;
        assert_eq!(s.active_model(), DEFAULT_OR_MODEL);
        s.provider = Provider::Ollama;
        assert_eq!(s.active_model(), DEFAULT_OLLAMA_MODEL);

        s.normalize();
        assert_eq!(s.gemini_model, DEFAULT_GEMINI_MODEL);
        assert_eq!(s.or_model, DEFAULT_OR_MODEL);
        assert_eq!(s.ollama_model, DEFAULT_OLLAMA_MODEL);
        assert_eq!(s.keybind, DEFAULT_KEYBIND);
    }

    #[test]
    fn normalizes_ollama_urls() {
        assert_eq!(normalize_ollama_url(""), DEFAULT_OLLAMA_BASE_URL);
        assert_eq!(
            normalize_ollama_url("localhost:11434/"),
            "http://localhost:11434"
        );
        assert_eq!(
            normalize_ollama_url("https://ollama.example.com///"),
            "https://ollama.example.com"
        );
    }
}

//! Settings aplikasi, dipersist sebagai JSON di
//! `$XDG_CONFIG_HOME/tally/settings.json` (fallback `~/.config/tally/`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::shared::theme::{Accent, ThemeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontSize {
    Small,
    Normal,
    Large,
}

impl FontSize {
    pub const ALL: [FontSize; 3] = [FontSize::Small, FontSize::Normal, FontSize::Large];

    pub fn label(self) -> &'static str {
        match self {
            FontSize::Small => "Small",
            FontSize::Normal => "Normal",
            FontSize::Large => "Large",
        }
    }

    pub fn scale(self) -> f32 {
        match self {
            FontSize::Small => 0.92,
            FontSize::Normal => 1.0,
            FontSize::Large => 1.08,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorMode {
    Split,
    Source,
    Preview,
}

impl EditorMode {
    pub const ALL: [EditorMode; 3] = [EditorMode::Split, EditorMode::Source, EditorMode::Preview];

    pub fn label(self) -> &'static str {
        match self {
            EditorMode::Split => "Split",
            EditorMode::Source => "Source",
            EditorMode::Preview => "Preview",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub theme: ThemeKind,
    pub accent: Accent,
    pub font_size: FontSize,
    pub editor_mode: EditorMode,
    pub show_sidebar: bool,
    pub reduce_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Dark,
            accent: Accent::Emerald,
            font_size: FontSize::Normal,
            editor_mode: EditorMode::Split,
            show_sidebar: true,
            reduce_motion: false,
        }
    }
}

pub fn settings_path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("tally").join("settings.json"))
}

pub fn load() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save(settings: &Settings) {
    let Some(path) = settings_path() else { return };
    let Some(dir) = path.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(path, json);
    }
}

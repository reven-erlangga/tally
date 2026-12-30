//! Settings aplikasi, dipersist sebagai JSON di
//! `$XDG_CONFIG_HOME/tally/settings.json` (fallback `~/.config/tally/`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::shared::i18n::Language;
use crate::shared::theme::{Accent, ThemeKind};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontSize {
    Small,
    Normal,
    Large,
}

impl FontSize {
    pub const ALL: [FontSize; 3] = [FontSize::Small, FontSize::Normal, FontSize::Large];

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

}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub theme: ThemeKind,
    pub accent: Accent,
    pub font_size: FontSize,
    pub editor_mode: EditorMode,
    pub show_sidebar: bool,
    pub reduce_motion: bool,
    /// Field baru: file lama tanpa field ini tetap terbaca (default English).
    #[serde(default)]
    pub language: Language,
    /// Lokasi folder vault (catatan `.md`). `None` = `~/tally`.
    /// Field baru: file lama tanpa field ini tetap terbaca.
    #[serde(default)]
    pub vault_path: Option<String>,
}

impl Settings {
    /// Folder vault efektif: `vault_path` bila di-set, selain itu `~/tally`
    /// (fallback `./tally` bila `$HOME` tidak ada).
    pub fn vault_root(&self) -> PathBuf {
        self.vault_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(default_vault_root)
    }
}

/// Lokasi vault default: `~/tally` (lihat header topbar & `.gitignore`).
pub fn default_vault_root() -> PathBuf {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("tally"))
        .unwrap_or_else(|| PathBuf::from("tally"))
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
            language: Language::English,
            vault_path: None,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::theme::{Accent, ThemeKind};

    #[test]
    fn settings_roundtrip_through_json() {
        let settings = Settings {
            theme: ThemeKind::System,
            accent: Accent::Violet,
            font_size: FontSize::Large,
            editor_mode: EditorMode::Preview,
            show_sidebar: false,
            reduce_motion: true,
            language: Language::Arabic,
            vault_path: Some("/home/u/notes".into()),
        };
        let json = serde_json::to_string(&settings).unwrap();
        let decoded: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.theme, ThemeKind::System);
        assert_eq!(decoded.accent, Accent::Violet);
        assert_eq!(decoded.font_size, FontSize::Large);
        assert_eq!(decoded.editor_mode, EditorMode::Preview);
        assert!(!decoded.show_sidebar);
        assert!(decoded.reduce_motion);
        assert_eq!(decoded.language, Language::Arabic);
        assert_eq!(decoded.vault_path.as_deref(), Some("/home/u/notes"));
    }

    #[test]
    fn old_settings_without_vault_path_still_load() {
        // File settings dari versi sebelum ada vault: field hilang → None
        // (vault jatuh ke default ~/tally), bukan error.
        let legacy = r#"{"theme":"Dark","accent":"Emerald","font_size":"Normal","editor_mode":"Split","show_sidebar":true,"reduce_motion":false,"language":"English"}"#;
        let decoded: Settings = serde_json::from_str(legacy).expect("file lama terbaca");
        assert_eq!(decoded.vault_path, None);
        assert!(decoded.vault_root().ends_with("tally"));
    }

    #[test]
    fn defaults_are_dark_emerald_normal_split() {
        let d = Settings::default();
        assert_eq!(d.theme, ThemeKind::Dark);
        assert_eq!(d.accent, Accent::Emerald);
        assert_eq!(d.font_size, FontSize::Normal);
        assert_eq!(d.editor_mode, EditorMode::Split);
        assert!(d.show_sidebar);
        assert!(!d.reduce_motion);
        assert_eq!(d.language, Language::English);
    }

    #[test]
    fn font_size_scales_are_ordered() {
        assert!(FontSize::Small.scale() < FontSize::Normal.scale());
        assert!(FontSize::Normal.scale() < FontSize::Large.scale());
    }

    #[test]
    fn partial_json_falls_back_to_defaults() {
        // Field yang hilang membuat decode gagal total -> default dipakai
        // pemanggil (load), bukan panic.
        let partial = r#"{"theme":"Light"}"#;
        assert!(serde_json::from_str::<Settings>(partial).is_err());
    }
}

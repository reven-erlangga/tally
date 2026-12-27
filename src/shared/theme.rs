//! Sistem desain terpusat: palet warna (light/dark × accent) dan skala
//! tipografi. Semua views membaca dari [`ThemePalette`] yang dihitung dari
//! settings — tidak ada lagi konstanta warna atau ukuran font yang tersebar.
//!
//! Skala tipografi (pasangan ukuran/line-height, px):
//! - micro 11/14 — label uppercase, badge
//! - caption 12/16 — meta, tag, keterangan
//! - body_sm 13/18 — navigasi, tombol, kutipan kartu
//! - body 14/21 — judul kartu, sel tabel, input
//! - body_l 15/24 — paragraf preview, isi editor
//! - heading 16/22 — judul note, heading kecil
//! - title 20/26 — judul halaman/board
//! - display 26/32 — empty state
//! - mono 13/19 — source & code block
//!
//! Hierarki warna hanya tiga tingkat: `text` (primer), `text_muted`
//! (sekunder), `text_faint` (tersier). Bobot font: NORMAL untuk isi,
//! MEDIUM untuk penekanan ringan, SEMIBOLD untuk heading/label,
//! BOLD hanya untuk logo/display.

use serde::{Deserialize, Serialize};

use gpui::{Hsla, WindowAppearance, rgb};

use crate::features::vault::note::{Priority, Status};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    #[default]
    Dark,
    Light,
    /// Mengikuti tema OS (light/dark) secara live.
    System,
}

impl ThemeKind {
}

/// Apakah penampilan window dari OS adalah dark?
pub fn appearance_is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Emerald,
    Sky,
    Violet,
    Amber,
    Rose,
}

impl Accent {
    pub const ALL: [Accent; 5] = [Accent::Emerald, Accent::Sky, Accent::Violet, Accent::Amber, Accent::Rose];

    /// (warna aksen, warna teks di atasnya) per mode tema.
    pub fn values(self, dark: bool) -> (u32, u32) {
        match (self, dark) {
            (Accent::Emerald, true) => (0x34d399, 0x062117),
            (Accent::Emerald, false) => (0x059669, 0xffffff),
            (Accent::Sky, true) => (0x38bdf8, 0x082f3f),
            (Accent::Sky, false) => (0x0284c7, 0xffffff),
            (Accent::Violet, true) => (0xa78bfa, 0x2e1065),
            (Accent::Violet, false) => (0x7c3aed, 0xffffff),
            (Accent::Amber, true) => (0xfbbf24, 0x451a03),
            (Accent::Amber, false) => (0xd97706, 0xffffff),
            (Accent::Rose, true) => (0xfb7185, 0x4c0519),
            (Accent::Rose, false) => (0xe11d48, 0xffffff),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemePalette {
    pub bg: u32,
    pub sidebar_bg: u32,
    pub panel_bg: u32,
    pub card_bg: u32,
    pub card_hover: u32,
    pub border: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub code_bg: u32,
    /// Skala tipografi (sudah dikali faktor ukuran font dari settings).
    pub font_micro: f32,
    pub font_micro_lh: f32,
    pub font_caption: f32,
    pub font_caption_lh: f32,
    pub font_body_sm: f32,
    pub font_body_sm_lh: f32,
    pub font_body: f32,
    pub font_body_lh: f32,
    pub font_body_l: f32,
    pub font_body_l_lh: f32,
    pub font_heading: f32,
    pub font_heading_lh: f32,
    pub font_title: f32,
    pub font_title_lh: f32,
    pub font_display: f32,
    pub font_display_lh: f32,
    pub font_mono: f32,
    pub font_mono_lh: f32,
    /// Arah teks efektif (dari bahasa aktif; di-set `AppState::palette`).
    pub rtl: bool,
    dark: bool,
}

impl ThemePalette {
    /// `font_scale`: 0.92 (kecil) / 1.0 (normal) / 1.08 (besar).
    /// `system_dark`: tema OS saat ini, hanya dipakai untuk `ThemeKind::System`.
    pub fn resolve(kind: ThemeKind, accent: Accent, font_scale: f32, system_dark: bool) -> Self {
        let dark = match kind {
            ThemeKind::Dark => true,
            ThemeKind::Light => false,
            ThemeKind::System => system_dark,
        };
        let (accent_hex, on_accent) = accent.values(dark);
        let (bg, sidebar_bg, panel_bg, card_bg, card_hover, border, text, text_muted, text_faint, code_bg) =
            if dark {
                (0x0f1116, 0x151920, 0x191e27, 0x212632, 0x272e3d, 0x2b313f, 0xe8ebf2, 0x9aa5b8, 0x69738a, 0x0a0c10)
            } else {
                (0xf7f8fa, 0xeef1f6, 0xffffff, 0xffffff, 0xeef2f8, 0xdfe4ec, 0x171c26, 0x5b6577, 0x8a94a6, 0xe8ecf3)
            };

        let s = font_scale;
        Self {
            bg,
            sidebar_bg,
            panel_bg,
            card_bg,
            card_hover,
            border,
            text,
            text_muted,
            text_faint,
            accent: accent_hex,
            on_accent,
            code_bg,
            font_micro: 11.0 * s,
            font_micro_lh: 14.0 * s,
            font_caption: 12.0 * s,
            font_caption_lh: 16.0 * s,
            font_body_sm: 13.0 * s,
            font_body_sm_lh: 18.0 * s,
            font_body: 14.0 * s,
            font_body_lh: 21.0 * s,
            font_body_l: 15.0 * s,
            font_body_l_lh: 24.0 * s,
            font_heading: 16.0 * s,
            font_heading_lh: 22.0 * s,
            font_title: 20.0 * s,
            font_title_lh: 26.0 * s,
            font_display: 26.0 * s,
            font_display_lh: 32.0 * s,
            font_mono: 13.0 * s,
            font_mono_lh: 19.0 * s,
            rtl: false,
            dark,
        }
    }

    pub fn is_dark(&self) -> bool {
        self.dark
    }

    pub fn status_color(&self, status: Status) -> Hsla {
        rgb(if self.dark {
            match status {
                Status::Backlog => 0x94a3b8,
                Status::Todo => 0x38bdf8,
                Status::InProgress => 0xfbbf24,
                Status::Done => 0x34d399,
            }
        } else {
            match status {
                Status::Backlog => 0x64748b,
                Status::Todo => 0x0284c7,
                Status::InProgress => 0xd97706,
                Status::Done => 0x059669,
            }
        })
        .into()
    }

    pub fn priority_color(&self, priority: Priority) -> Hsla {
        rgb(if self.dark {
            match priority {
                Priority::Low => 0x94a3b8,
                Priority::Medium => 0xfbbf24,
                Priority::High => 0xf87171,
            }
        } else {
            match priority {
                Priority::Low => 0x64748b,
                Priority::Medium => 0xd97706,
                Priority::High => 0xdc2626,
            }
        })
        .into()
    }

    /// Indeks warna project dari nama (hash) — dipakai untuk project
    /// yang belum punya warna pilihan eksplisit dari user.
    pub fn project_color_index_for_name(project: &str) -> usize {
        let hash: u32 = project.bytes().map(|b| b as u32).sum();
        (hash as usize) % 6
    }

    pub fn project_palette(&self) -> [u32; 6] {
        if self.dark {
            [0x34d399, 0x38bdf8, 0xf472b6, 0xfbbf24, 0xa78bfa, 0xfb923c]
        } else {
            [0x059669, 0x0284c7, 0xdb2777, 0xd97706, 0x7c3aed, 0xea580c]
        }
    }

    pub fn project_color_by_index(&self, ix: usize) -> Hsla {
        rgb(self.project_palette()[ix % 6]).into()
    }
}

/// Salin palet Tally ke Theme global GPUI Kit agar komponen kit
/// (Button, Switch, Checkbox, dst.) mengikuti tema & aksen aplikasi,
/// termasuk skala font. Dipanggil sekali saat init dan setiap kali
/// settings berubah (termasuk pergantian tema OS untuk mode System).
pub fn apply_kit_theme(cx: &mut gpui::App, palette: &ThemePalette) {
    use gpui_kit::component::theme::{Theme, ThemeMode};

    let hsla = |hex: u32| Hsla::from(rgb(hex));
    let accent = hsla(palette.accent);
    let on_accent = hsla(palette.on_accent);
    let bg = hsla(palette.bg);
    let sidebar_bg = hsla(palette.sidebar_bg);
    let panel_bg = hsla(palette.panel_bg);
    let card_bg = hsla(palette.card_bg);
    let card_hover = hsla(palette.card_hover);
    let border = hsla(palette.border);
    let text = hsla(palette.text);
    let text_muted = hsla(palette.text_muted);

    // Mode harus diubah di update terpisah: perubahan mode memuat ulang
    // tema terdaftar (menimpa colors), jadi edit warna dilakukan setelahnya
    // agar tidak tertimpa token default kit yang terang.
    Theme::update(cx, |theme| {
        theme.mode = if palette.is_dark() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
    });
    Theme::update(cx, |theme| {
        theme.font_size = gpui::px(palette.font_body);
        theme.mono_font_size = gpui::px(palette.font_mono);
        theme.colors.background = bg;
        theme.colors.foreground = text;
        theme.colors.primary = accent;
        theme.colors.primary_hover = accent.opacity(0.9);
        theme.colors.primary_active = accent;
        theme.colors.primary_foreground = on_accent;
        theme.colors.button_primary = accent;
        theme.colors.button_primary_hover = accent.opacity(0.9);
        theme.colors.button_primary_active = accent;
        theme.colors.button_primary_foreground = on_accent;
        theme.colors.secondary = card_bg;
        theme.colors.secondary_hover = card_hover;
        theme.colors.secondary_active = card_bg;
        theme.colors.secondary_foreground = text;
        theme.colors.button_secondary = card_bg;
        theme.colors.button_secondary_hover = card_hover;
        theme.colors.button_secondary_active = card_bg;
        theme.colors.button_secondary_foreground = text;
        theme.colors.muted = panel_bg;
        theme.colors.muted_foreground = text_muted;
        theme.colors.accent = card_hover;
        theme.colors.accent_foreground = text;
        theme.colors.border = border;
        theme.colors.input = bg;
        theme.colors.caret = accent;
        theme.colors.ring = accent;
        theme.colors.popover = panel_bg;
        theme.colors.popover_foreground = text;
        theme.colors.group_box = panel_bg;
        theme.colors.group_box_foreground = text;
        theme.colors.sidebar = sidebar_bg;
        theme.colors.sidebar_foreground = text;
        theme.colors.sidebar_accent = card_bg;
        theme.colors.sidebar_accent_foreground = text;
        theme.colors.sidebar_border = border;
        theme.colors.sidebar_primary = accent;
        theme.colors.sidebar_primary_foreground = on_accent;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_palettes_differ() {
        let dark = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.0, false);
        let light = ThemePalette::resolve(ThemeKind::Light, Accent::Emerald, 1.0, true);
        assert_ne!(dark.bg, light.bg);
        assert_ne!(dark.text, light.text);
        assert!(dark.is_dark());
        assert!(!light.is_dark());
    }

    #[test]
    fn system_theme_follows_the_os_flag() {
        let when_os_dark = ThemePalette::resolve(ThemeKind::System, Accent::Sky, 1.0, true);
        let when_os_light = ThemePalette::resolve(ThemeKind::System, Accent::Sky, 1.0, false);
        let forced_dark = ThemePalette::resolve(ThemeKind::Dark, Accent::Sky, 1.0, false);
        assert_eq!(when_os_dark.bg, forced_dark.bg);
        assert_ne!(when_os_dark.bg, when_os_light.bg);
    }

    #[test]
    fn font_scale_multiplies_the_type_scale() {
        let small = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 0.92, false);
        let normal = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.0, false);
        let large = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.08, false);
        assert!(small.font_body < normal.font_body);
        assert!(normal.font_body < large.font_body);
        assert!((normal.font_body_l - 15.0).abs() < 0.01);
        assert!((normal.font_mono_lh - 19.0).abs() < 0.01);
    }

    #[test]
    fn every_accent_has_distinct_on_accent_values() {
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            let mut seen = Vec::new();
            for accent in Accent::ALL {
                let (hex, on_hex) = accent.values(kind == ThemeKind::Dark);
                assert!(!seen.contains(&hex), "accent hex kembar untuk {accent:?}");
                seen.push(hex);
                assert_ne!(hex, on_hex);
            }
        }
    }

    #[test]
    fn project_color_index_is_stable_and_in_range() {
        assert_eq!(
            ThemePalette::project_color_index_for_name("tally"),
            ThemePalette::project_color_index_for_name("tally")
        );
        for name in ["a", "tally", "dotfiles", "infra-notes", ""] {
            assert!(ThemePalette::project_color_index_for_name(name) < 6);
        }
        let palette = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.0, false);
        assert_eq!(palette.project_palette().len(), 6);
        assert_eq!(palette.project_color_by_index(0), palette.project_color_by_index(6));
    }

    #[test]
    fn status_and_priority_colors_track_the_mode() {
        let dark = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.0, false);
        let light = ThemePalette::resolve(ThemeKind::Light, Accent::Emerald, 1.0, false);
        assert_ne!(dark.status_color(Status::Done), light.status_color(Status::Done));
        assert_ne!(
            dark.priority_color(Priority::High),
            light.priority_color(Priority::High)
        );
    }
}

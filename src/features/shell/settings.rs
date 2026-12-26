//! Halaman Settings (gaya referensi "Remote"): judul besar, lalu per
//! section sebuah card membulat berisi baris-baris setting — ikon,
//! judul, deskripsi, dan kontrol (segmented / toggle) rata kanan.
//! Perubahan langsung dipersist ke `~/.config/tally/settings.json`.

use gpui::{AnyElement, Context, Hsla, div, prelude::*, px, rgb};
use gpui_icons::{LucideIcon, lucide};

use crate::app::TallyApp;
use crate::app::settings::{EditorMode, FontSize};
use crate::shared::theme::{Accent, ThemeKind, ThemePalette};

impl TallyApp {
    fn apply_settings(&mut self, cx: &mut Context<Self>) {
        crate::app::settings::save(&self.state.settings);
        // Samakan chrome window dengan tema pilihan (no-op di Linux,
        // efektif di macOS); System melepas override & membaca ulang OS.
        cx.set_window_appearance(match self.state.settings.theme {
            ThemeKind::Dark => Some(gpui::WindowAppearance::Dark),
            ThemeKind::Light => Some(gpui::WindowAppearance::Light),
            ThemeKind::System => None,
        });
        if self.state.settings.theme == ThemeKind::System {
            self.state.system_dark =
                crate::shared::theme::appearance_is_dark(cx.window_appearance());
        }
        let t = self.state.palette();
        self.search_input.update(cx, |input, _| {
            input.accent = t.accent;
            input.text_color = t.text;
            input.font_size = t.font_body;
            input.font_lh = t.font_body_lh;
        });
        self.project_input.update(cx, |input, _| {
            input.accent = t.accent;
            input.text_color = t.text;
            input.font_size = t.font_body;
            input.font_lh = t.font_body_lh;
        });
        cx.notify();
    }

    pub fn render_settings_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let settings = self.state.settings;
        let icon_color: Hsla = rgb(t.text_muted).into();

        // --- Kontrol segmented: tema
        let mut theme_segmented = segmented_container(t);
        for (ix, kind) in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::System]
            .into_iter()
            .enumerate()
        {
            let selected = settings.theme == kind;
            theme_segmented = theme_segmented.child(segmented_button(
                ("theme-option", ix),
                kind.label(),
                selected,
                t,
                cx,
                move |this, cx| {
                    this.state.settings.theme = kind;
                    this.apply_settings(cx);
                },
            ));
        }

        // --- Kontrol lingkaran aksen
        let mut accent_row = div().flex().items_center().gap_2();
        for (ix, accent) in Accent::ALL.into_iter().enumerate() {
            let (hex, on_hex) = accent.values(t.is_dark());
            let selected = settings.accent == accent;
            accent_row = accent_row.child(
                div()
                    .id(("accent-option", ix))
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(hex))
                    .border_2()
                    .border_color(if selected { rgb(t.text) } else { rgb(t.border) })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(px(t.font_body))
                    .line_height(px(t.font_body_lh))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(on_hex))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.settings.accent = accent;
                        this.apply_settings(cx);
                    }))
                    .child(if selected { "✓" } else { "" }),
            );
        }

        // --- Kontrol segmented: ukuran font
        let mut font_segmented = segmented_container(t);
        for (ix, size) in FontSize::ALL.into_iter().enumerate() {
            let selected = settings.font_size == size;
            font_segmented = font_segmented.child(segmented_button(
                ("font-size", ix),
                size.label(),
                selected,
                t,
                cx,
                move |this, cx| {
                    this.state.settings.font_size = size;
                    this.apply_settings(cx);
                },
            ));
        }

        // --- Kontrol segmented: mode editor
        let mut editor_segmented = segmented_container(t);
        for (ix, mode) in EditorMode::ALL.into_iter().enumerate() {
            let selected = settings.editor_mode == mode;
            editor_segmented = editor_segmented.child(segmented_button(
                ("editor-mode", ix),
                mode.label(),
                selected,
                t,
                cx,
                move |this, cx| {
                    this.state.settings.editor_mode = mode;
                    this.apply_settings(cx);
                },
            ));
        }

        let accent_icon = div()
            .w(px(18.0))
            .h(px(18.0))
            .rounded_full()
            .bg(rgb(settings.accent.values(t.is_dark()).0))
            .border_1()
            .border_color(rgb(t.border))
            .into_any_element();

        let appearance_card = settings_card(
            t,
            vec![
                setting_row(
                    icon(LucideIcon::Monitor, icon_color, t.font_body * 1.3),
                    "Theme",
                    "Dark, light, or follow your operating system. System updates live when your OS theme changes.",
                    theme_segmented.into_any_element(),
                    t,
                ),
                setting_row(
                    accent_icon,
                    "Accent color",
                    "Used for highlights, primary buttons, and the active state in the sidebar.",
                    accent_row.into_any_element(),
                    t,
                ),
                setting_row(
                    icon(LucideIcon::Type, icon_color, t.font_body * 1.3),
                    "Text size",
                    "Scales all interface typography. Note content keeps its own spacing.",
                    font_segmented.into_any_element(),
                    t,
                ),
            ],
        );

        let editor_card = settings_card(
            t,
            vec![setting_row(
                icon(LucideIcon::Columns2, icon_color, t.font_body * 1.3),
                "Default editor view",
                "How a note opens when you click a card. You can still switch panes from the editor toolbar.",
                editor_segmented.into_any_element(),
                t,
            )],
        );

        let interface_card = settings_card(
            t,
            vec![
                setting_row(
                    icon(LucideIcon::PanelLeft, icon_color, t.font_body * 1.3),
                    "Show sidebar",
                    "The left panel with projects, tags, and settings.",
                    toggle_switch("toggle-sidebar", settings.show_sidebar, t, cx, |this, cx| {
                        this.state.settings.show_sidebar = !this.state.settings.show_sidebar;
                        this.apply_settings(cx);
                    }),
                    t,
                ),
                setting_row(
                    icon(LucideIcon::Activity, icon_color, t.font_body * 1.3),
                    "Reduce motion",
                    "Turns off page transitions and drag-and-drop animations.",
                    toggle_switch("toggle-motion", settings.reduce_motion, t, cx, |this, cx| {
                        this.state.settings.reduce_motion = !this.state.settings.reduce_motion;
                        this.apply_settings(cx);
                    }),
                    t,
                ),
            ],
        );

        div()
            .id("settings-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .px(px(40.0))
                    .py(px(32.0))
                    .flex()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(880.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(t.font_display))
                                    .line_height(px(t.font_display_lh))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(t.text))
                                    .child("Settings"),
                            )
                            .child(div().mt_7().child(section("Appearance", t, appearance_card)))
                            .child(div().mt_7().child(section("Editor", t, editor_card)))
                            .child(div().mt_7().child(section("Interface", t, interface_card)))
                            .child(
                                div()
                                    .mt_6()
                                    .text_size(px(t.font_caption))
                                    .line_height(px(t.font_caption_lh))
                                    .text_color(rgb(t.text_faint))
                                    .child("Changes are saved automatically to ~/.config/tally/settings.json"),
                            ),
                    ),
            )
    }
}

/// Ikon Lucide dengan ukuran proporsional terhadap skala font tema.
fn icon(icon: LucideIcon, color: Hsla, size: f32) -> AnyElement {
    lucide(icon)
        .size(px(size))
        .text_color(color)
        .into_any_element()
}

fn section(label: &str, t: ThemePalette, card: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .mb_3()
                .text_size(px(t.font_body))
                .line_height(px(t.font_body_lh))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(t.text))
                .child(label.to_string()),
        )
        .child(card)
}

fn settings_card(t: ThemePalette, rows: Vec<AnyElement>) -> impl IntoElement {
    div()
        .p_5()
        .rounded_xl()
        .bg(rgb(t.panel_bg))
        .border_1()
        .border_color(rgb(t.border))
        .flex()
        .flex_col()
        .gap_5()
        .children(rows)
}

fn setting_row(
    icon: AnyElement,
    title: &str,
    desc: &str,
    control: AnyElement,
    t: ThemePalette,
) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap_4()
        .child(
            div()
                .w(px(t.font_body * 1.45))
                .flex_shrink_0()
                .flex()
                .justify_center()
                .pt(px(2.0))
                .child(icon),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(t.font_body))
                        .line_height(px(t.font_body_lh))
                        .text_color(rgb(t.text))
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(t.font_caption))
                        .line_height(px(t.font_caption_lh))
                        .text_color(rgb(t.text_muted))
                        .child(desc.to_string()),
                ),
        )
        .child(control)
        .into_any_element()
}

fn segmented_container(t: ThemePalette) -> gpui::Div {
    div()
        .flex()
        .gap_1()
        .p_1()
        .rounded_lg()
        .bg(rgb(t.bg))
        .border_1()
        .border_color(rgb(t.border))
        .flex_shrink_0()
}

fn segmented_button(
    id: (&'static str, usize),
    label: &str,
    selected: bool,
    t: ThemePalette,
    cx: &mut Context<TallyApp>,
    on_click: impl Fn(&mut TallyApp, &mut Context<TallyApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .when(selected, |this| this.bg(rgb(t.card_hover)))
        .hover(|style| style.bg(rgb(t.card_hover)))
        .text_size(px(t.font_body_sm))
        .line_height(px(t.font_body_sm_lh))
        .font_weight(if selected {
            gpui::FontWeight::SEMIBOLD
        } else {
            gpui::FontWeight::NORMAL
        })
        .text_color(if selected { rgb(t.text) } else { rgb(t.text_muted) })
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .child(label.to_string())
}

fn toggle_switch(
    id: &'static str,
    value: bool,
    t: ThemePalette,
    cx: &mut Context<TallyApp>,
    on_click: impl Fn(&mut TallyApp, &mut Context<TallyApp>) + 'static,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .flex_shrink_0()
        .child(
            div()
                .text_size(px(t.font_caption))
                .line_height(px(t.font_caption_lh))
                .text_color(rgb(t.text_muted))
                .child(if value { "On" } else { "Off" }),
        )
        .child(
            div()
                .id(id)
                .relative()
                .w(px(44.0))
                .h(px(24.0))
                .rounded_full()
                .bg(if value { rgb(t.accent) } else { rgb(t.border) })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
                .child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .left(px(if value { 22.0 } else { 2.0 }))
                        .w(px(20.0))
                        .h(px(20.0))
                        .rounded_full()
                        .bg(rgb(0xffffff))
                        .shadow_sm(),
                ),
        )
        .into_any_element()
}

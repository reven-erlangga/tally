//! Modal "New project": nama + pilihan warna, dengan animasi buka/tutup
//! yang sama seperti palette pencarian global (fase Open → Closing).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, Window, div, ease_in_out, prelude::*, px, rgb,
};
use gpui_icons::lucide;
use gpui_kit::component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
};

use crate::app::TallyApp;
use crate::app::state::{ModalPhase, View};
use crate::features::search::input::TextInputEvent;
use crate::shared::project_icons::{ICON_COUNT, icon_at};

impl TallyApp {
    pub fn open_project_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.project_phase = ModalPhase::Open;
        self.state.project_generation += 1;
        self.state.project_icon_panel = ModalPhase::Closed;
        self.state.project_icon_generation += 1;
        self.state.project_error = None;
        self.project_input.update(cx, |input, _| input.clear());
        let handle = self.project_input.read(cx).focus_handle.clone();
        window.focus(&handle, cx);
        cx.notify();
    }

    pub fn close_project_modal(&mut self, cx: &mut Context<Self>) {
        if self.state.project_phase != ModalPhase::Open {
            return;
        }
        self.state.project_phase = ModalPhase::Closing;
        self.state.project_generation += 1;
        // Panel ikon ikut mengunci diri; pembukaan berikutnya mulai bersih.
        self.state.project_icon_panel = ModalPhase::Closed;
        self.state.project_icon_generation += 1;
        let generation = self.state.project_generation;
        let input = self.project_input.clone();
        let waited = cx.background_spawn(async move {
            std::thread::sleep(Duration::from_millis(150));
        });
        cx.spawn(async move |weak, cx| {
            waited.await;
            input.update(cx, |input, _| input.clear());
            weak.update(cx, |this, _| {
                if this.state.project_generation == generation {
                    this.state.project_phase = ModalPhase::Closed;
                    this.state.project_error = None;
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn submit_project(&mut self, cx: &mut Context<Self>) {
        let name = self.project_input.read(cx).content().trim().to_string();
        if name.is_empty() {
            self.state.project_error =
                Some(self.state.strings().project_name_empty_error.to_string());
            cx.notify();
            return;
        }
        if self
            .state
            .create_project(
                &name,
                self.state.project_color_selected,
                self.state.project_icon_selected,
            )
        {
            self.state.project_error = None;
            self.close_project_modal(cx);
            // Proyek baru dibuka kanbannya saja (tanpa chart/kartu dashboard).
            self.state.set_view(View::Kanban);
        } else {
            self.state.project_error =
                Some(self.state.strings().project_name_dup_error.to_string());
            cx.notify();
        }
    }

    pub fn on_project_input_event(&mut self, event: &TextInputEvent, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Submit => self.submit_project(cx),
            TextInputEvent::Cancel => self.close_project_modal(cx),
            TextInputEvent::Navigate(_) => {}
        }
    }

    /// Buka/tutup panel pemilih ikon (dropdown di dalam modal).
    pub fn toggle_icon_panel(&mut self, cx: &mut Context<Self>) {
        if self.state.project_icon_panel == ModalPhase::Open {
            self.close_icon_panel(cx);
            return;
        }
        self.state.project_icon_panel = ModalPhase::Open;
        self.state.project_icon_generation += 1;
        cx.notify();
    }

    /// Tutup panel dengan animasi keluar; state akhir `Closed` hanya
    /// dipasang bila tidak ada buka/tutup lebih baru (guard generasi).
    pub fn close_icon_panel(&mut self, cx: &mut Context<Self>) {
        if self.state.project_icon_panel != ModalPhase::Open {
            return;
        }
        self.state.project_icon_panel = ModalPhase::Closing;
        self.state.project_icon_generation += 1;
        let generation = self.state.project_icon_generation;
        let waited = cx.background_spawn(async move {
            std::thread::sleep(Duration::from_millis(140));
        });
        cx.spawn(async move |weak, cx| {
            waited.await;
            weak.update(cx, |this, cx| {
                if this.state.project_icon_generation == generation {
                    this.state.project_icon_panel = ModalPhase::Closed;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn render_project_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();

        // Grid ikon: 8 kolom × 6 baris, urutan mengikuti katalog shared.
        // Lebar grid dipatok ke 8 sel (bukan `flex_1`) supaya jumlah kolom
        // tidak bergeser saat ukuran font/panel berubah.
        const ICON_COLUMNS: f32 = 8.0;
        const ICON_CELL: f32 = 44.0;
        const ICON_GAP: f32 = 6.0;
        let grid_width = ICON_COLUMNS * ICON_CELL + (ICON_COLUMNS - 1.0) * ICON_GAP;

        let mut icons = div()
            .flex()
            .flex_wrap()
            .gap_1p5()
            .w(px(grid_width))
            .when(t.rtl, |this| this.flex_row_reverse());
        for ix in 0..ICON_COUNT {
            let selected = self.state.project_icon_selected == ix;
            let tint: gpui::Hsla = if selected {
                rgb(t.accent).into()
            } else {
                rgb(t.text_muted).into()
            };
            icons = icons.child(
                div()
                    .id(("project-icon", ix))
                    .debug_selector(move || format!("project-icon-{ix}"))
                    .w(px(ICON_CELL))
                    .h(px(ICON_CELL))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .border_1()
                    .border_color(if selected { rgb(t.accent) } else { rgb(t.border) })
                    .bg(if selected {
                        rgb(t.accent).opacity(0.16)
                    } else {
                        rgb(t.bg)
                    })
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(t.accent)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.project_icon_selected = ix;
                        this.state.project_error = None;
                        this.close_icon_panel(cx);
                    }))
                    .child(
                        lucide(icon_at(ix)).size(px(20.0)).text_color(tint),
                    ),
            );
        }

        // Pemicu pemilih ikon: ikon terpilih, duduk di dalam baris input.
        let trigger_open = self.state.project_icon_panel != ModalPhase::Closed;
        let trigger_tint: gpui::Hsla = rgb(t.accent).into();
        let trigger = div()
            .id("project-icon-trigger")
            .debug_selector(|| "project-icon-trigger".to_string())
            .w(px(40.0))
            .h(px(40.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_1()
            .border_color(if trigger_open {
                rgb(t.accent)
            } else {
                rgb(t.border)
            })
            .bg(if trigger_open {
                rgb(t.accent).opacity(0.16)
            } else {
                rgb(t.bg)
            })
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(t.accent)))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_icon_panel(cx)))
            .child(
                lucide(icon_at(self.state.project_icon_selected))
                    .size(px(20.0))
                    .text_color(trigger_tint),
            );

        // Dropdown ikon: absolute di bawah baris input, dirender deferred
        // supaya menumpuk di atas baris warna & tombol (urutan paint GPUI).
        let dropdown = if self.state.project_icon_panel == ModalPhase::Closed {
            None
        } else {
            let panel_bg = div()
                .id("project-icon-panel")
                .debug_selector(|| "project-icon-panel".to_string())
                .absolute()
                .top(px(52.0))
                .left_0()
                .flex()
                .flex_col()
                .gap_2()
                .w(px(grid_width + 16.0))
                .p_2()
                .rounded_lg()
                .bg(rgb(t.panel_bg))
                .border_1()
                .border_color(rgb(t.border))
                .shadow_lg()
                .child(
                    div()
                        .text_size(px(t.font_micro))
                        .line_height(px(t.font_micro_lh))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(t.text_faint))
                        .child(s.icon_label),
                )
                .child(icons);
            let card = if self.state.settings.reduce_motion {
                panel_bg.into_any_element()
            } else {
                let generation = self.state.project_icon_generation as usize;
                match self.state.project_icon_panel {
                    ModalPhase::Closing => panel_bg
                        .with_animation(
                            ("project-icon-panel-out", generation),
                            Animation::new(Duration::from_millis(120)).with_easing(ease_in_out),
                            |el, delta| el.opacity(1.0 - delta).mt(px(delta * -6.0)),
                        )
                        .into_any_element(),
                    _ => panel_bg
                        .with_animation(
                            ("project-icon-panel-in", generation),
                            Animation::new(Duration::from_millis(150)).with_easing(ease_in_out),
                            |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -6.0)),
                        )
                        .into_any_element(),
                }
            };
            Some(gpui::deferred(card))
        };

        // Baris input nama: pemicu ikon + field teks, dengan dropdown
        // menempel di bawahnya (posisi absolute, tidak menggeser layout).
        let mut input_row = div()
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .when(t.rtl, |this| this.flex_row_reverse())
            .child(trigger)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(t.bg))
                    .border_1()
                    .border_color(rgb(t.border))
                    .child(self.project_input.clone()),
            );
        if let Some(dropdown) = dropdown {
            input_row = input_row.child(dropdown);
        }

        let mut circles = div()
            .flex()
            .items_center()
            .gap_2()
            .when(t.rtl, |this| this.flex_row_reverse());
        for (ix, hex) in t.project_palette().into_iter().enumerate() {
            let selected = self.state.project_color_selected == ix;
            circles = circles.child(
                div()
                    .id(("project-color", ix))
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
                    .text_color(rgb(0xffffff))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.project_color_selected = ix;
                        this.state.project_error = None;
                        cx.notify();
                    }))
                    .child(if selected { "✓" } else { "" }),
            );
        }

        let mut panel = div()
            .id("project-panel")
            .w(px(440.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded_xl()
            .bg(rgb(t.panel_bg))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(t.font_title))
                            .line_height(px(t.font_title_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .when(t.rtl, |this| this.text_right())
                            .child(s.new_project_title),
                    )
                    .child(
                        div()
                            .text_size(px(t.font_caption))
                            .line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_muted))
                            .when(t.rtl, |this| this.text_right())
                            .child(s.new_project_desc),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(t.font_micro))
                            .line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text_faint))
                            .child(s.name_label),
                    )
                    .child(input_row),
            );

        if let Some(error) = &self.state.project_error {
            panel = panel.child(
                div()
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(0xfb7185))
                    .child(error.clone()),
            );
        }

        panel = panel
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(t.font_micro))
                            .line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text_faint))
                            .child(s.color_label),
                    )
                    .child(circles),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(t.rtl, |this| this.flex_row_reverse())
                    .child(div().flex_1())
                    .child(
                        Button::new("project-cancel")
                            .outline()
                            .small()
                            .label(s.cancel)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_project_modal(cx);
                            })),
                    )
                    .child(
                        Button::new("project-create")
                            .primary()
                            .small()
                            .label(s.create_project)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_project(cx);
                            })),
                    ),
            );

        let overlay = div()
            .id("project-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).opacity(0.45))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| this.close_project_modal(cx)))
            .child(panel);

        let generation = self.state.project_generation as usize;
        if self.state.settings.reduce_motion {
            return overlay.into_any_element();
        }
        match self.state.project_phase {
            ModalPhase::Closing => overlay
                .with_animation(
                    ("project-modal-out", generation),
                    Animation::new(Duration::from_millis(150)).with_easing(ease_in_out),
                    |el, delta| el.opacity(1.0 - delta).mt(px(delta * -8.0)),
                )
                .into_any_element(),
            _ => overlay
                .with_animation(
                    ("project-modal-in", generation),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -12.0)),
                )
                .into_any_element(),
        }
    }
}

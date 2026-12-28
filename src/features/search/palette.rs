//! Palette pencarian global: overlay di tengah atas layar, hasil dari
//! `query::search_notes` atas **semua** note (judul, isi, tag, project).
//! Dibuka lewat search box di header atau Ctrl+K.
//!
//! Animasi modal: masuk fade+slide-down 200ms; tutup mulai fase
//! `Closing` (fade+slide-up 150ms) lalu unmount via Timer — generation
//! counter mencegah timer lama menutup modal yang dibuka ulang.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, Window, div, ease_in_out, prelude::*, px, rgb,
};

use crate::app::TallyApp;
use crate::app::state::ModalPhase;
use crate::features::search::input::TextInputEvent;
use crate::features::search::query::search_notes;
use crate::shared::ui::{TextField, dot, pill};

impl TallyApp {
    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.search_phase = ModalPhase::Open;
        self.state.search_generation += 1;
        self.state.search_selected = 0;
        let handle = self.search_input.read(cx).focus_handle.clone();
        window.focus(&handle, cx);
        cx.notify();
    }

    pub fn toggle_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.search_phase {
            ModalPhase::Closed | ModalPhase::Closing => self.open_search(window, cx),
            ModalPhase::Open => self.close_search(cx),
        }
    }

    /// Mulai animasi tutup; penghapusan dari layar terjadi setelah animasi
    /// selesai (150ms), kecuali modal dibuka ulang sebelum itu.
    pub fn close_search(&mut self, cx: &mut Context<Self>) {
        if self.state.search_phase != ModalPhase::Open {
            return;
        }
        self.state.search_phase = ModalPhase::Closing;
        self.state.search_generation += 1;
        let generation = self.state.search_generation;
        let input = self.search_input.clone();
        let waited = cx.background_spawn(async move {
            std::thread::sleep(Duration::from_millis(150));
        });
        cx.spawn(async move |weak, cx| {
            waited.await;
            input.update(cx, |input, _| input.clear());
            weak.update(cx, |this, _| {
                if this.state.search_generation == generation {
                    this.state.search_phase = ModalPhase::Closed;
                    this.state.search_selected = 0;
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn on_search_event(&mut self, event: &TextInputEvent, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Cancel => self.close_search(cx),
            TextInputEvent::Navigate(delta) => {
                let query = self.search_input.read(cx).content().to_string();
                let len = search_notes(&self.state.notes, &query).len();
                if len > 0 {
                    let sel = self.state.search_selected;
                    self.state.search_selected = if *delta > 0 {
                        (sel + 1) % len
                    } else {
                        (sel + len - 1) % len
                    };
                    cx.notify();
                }
            }
            TextInputEvent::Submit => {
                let query = self.search_input.read(cx).content().to_string();
                let hits = search_notes(&self.state.notes, &query);
                let sel = self.state.search_selected.min(hits.len().saturating_sub(1));
                if let Some(hit) = hits.get(sel) {
                    let id = hit.note_id;
                    self.close_search(cx);
                    self.state.open_note(id);
                }
            }
        }
    }

    pub fn render_search_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let query = self.search_input.read(cx).content().to_string();
        let hits = search_notes(&self.state.notes, &query);
        let selected = if hits.is_empty() {
            0
        } else {
            self.state.search_selected.min(hits.len() - 1)
        };

        let mut results = div()
            .id("search-results")
            .h(px(360.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .p_2();

        if hits.is_empty() {
            results = results.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .text_size(px(t.font_body))
                    .line_height(px(t.font_body_lh))
                    .text_color(rgb(t.text_faint))
                    .child(s.search_no_results.replace("{q}", &query)),
            );
        }

        for (ix, hit) in hits.into_iter().enumerate() {
            let Some(note) = self.state.note(hit.note_id) else {
                continue;
            };
            let is_selected = ix == selected;
            let id = note.id;
            results = results.child(
                div()
                    .id(("search-hit", ix))
                    .flex()
                    .when(t.rtl, |this| this.flex_row_reverse())
                    .items_start()
                    .gap_3()
                    .p_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .when(is_selected, |this| this.bg(rgb(t.card_hover)))
                    .hover(|style| style.bg(rgb(t.card_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.close_search(cx);
                        this.state.open_note(id);
                    }))
                    .child(div().pt_1().child(dot(
                        t.project_color_by_index(self.state.project_color_index(&note.project)),
                    )))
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
                                    .when(t.rtl, |this| this.text_right())
                                    .font_weight(if is_selected {
                                        gpui::FontWeight::SEMIBOLD
                                    } else {
                                        gpui::FontWeight::MEDIUM
                                    })
                                    .text_color(if is_selected {
                                        rgb(t.text)
                                    } else {
                                        rgb(t.text_muted)
                                    })
                                    .child(note.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(t.font_caption))
                                    .line_height(px(t.font_caption_lh))
                                    .text_color(rgb(t.text_faint))
                                    .when(t.rtl, |this| this.text_right())
                                    .child(hit.snippet.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap_1()
                            .child(pill(s.status_label(note.status), t.status_color(note.status)))
                            .child(
                                div()
                                    .text_size(px(t.font_caption))
                                    .line_height(px(t.font_caption_lh))
                                    .text_color(rgb(t.text_muted))
                                    .child(note.project.clone()),
                            ),
                    ),
            );
        }

        let panel = div()
            .id("search-panel")
            .w(px(640.0))
            .flex()
            .flex_col()
            .rounded_xl()
            .bg(rgb(t.panel_bg))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(t.border))
                    .child(
                        div()
                            .text_size(px(t.font_micro))
                            .line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text_faint))
                            .child(s.search_title),
                    )
                    .child(TextField::new("search-field", &t, self.search_input.clone()).bare()),
            )
            .child(results)
            .child(
                div()
                    .px_3()
                    .py_2()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(s.search_hints),
            );

        let overlay = div()
            .id("search-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).opacity(0.45))
            .flex()
            .justify_center()
            .items_start()
            .pt(px(72.0))
            .on_click(cx.listener(|this, _, _, cx| this.close_search(cx)))
            .child(panel);

        let generation = self.state.search_generation as usize;
        match self.state.search_phase {
            ModalPhase::Closing => overlay
                .with_animation(
                    ("search-modal-out", generation),
                    Animation::new(Duration::from_millis(150)).with_easing(ease_in_out),
                    |el, delta| el.opacity(1.0 - delta).mt(px(delta * -8.0)),
                )
                .into_any_element(),
            _ => overlay
                .with_animation(
                    ("search-modal-in", generation),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -12.0)),
                )
                .into_any_element(),
        }
    }
}

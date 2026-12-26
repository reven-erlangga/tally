//! Topbar: logo, vault + pencarian (visual, input asli di tahap berikutnya),
//! toggle Board/Editor, tombol New Note.

use gpui::{div, prelude::*, px, rgb};

use crate::app::TallyApp;
use crate::app::state::View;

impl TallyApp {
    pub fn render_header(&self, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let view = self.state.view;
        let selected = self.state.selected_note.is_some();

        let mut toggle = div()
            .flex()
            .items_center()
            .gap_1()
            .p_1()
            .rounded_lg()
            .bg(rgb(t.panel_bg))
            .border_1()
            .border_color(rgb(t.border));

        for (ix, (label, target)) in [("Board", View::Board), ("Editor", View::Editor)]
            .into_iter()
            .enumerate()
        {
            let active = view == target;
            // Editor hanya bisa dibuka bila ada kartu terpilih.
            let enabled = target == View::Board || selected;
            toggle = toggle.child(
                div()
                    .id(("view-toggle", ix))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(active, |this| this.bg(rgb(t.card_hover)))
                    .when(!enabled, |this| this.opacity(0.4))
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(if active {
                        rgb(t.text)
                    } else {
                        rgb(t.text_muted)
                    })
                    .on_click(cx.listener(move |this, _, _, _| {
                        if target == View::Board || this.state.selected_note.is_some() {
                            this.state.set_view(target);
                        }
                    }))
                    .child(label),
            );
        }

        div()
            .h(px(54.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .bg(rgb(t.sidebar_bg))
            .border_b_1()
            .border_color(rgb(t.border))
            // Logo
            .child(
                div().flex().items_center().gap_2().flex_shrink_0().child(
                    div()
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded_md()
                        .bg(rgb(t.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(t.on_accent))
                        .child("\u{2713}"),
                ).child(
                    div().flex().flex_col().child(
                        div()
                            .text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .child("Tally"),
                    ).child(
                        div()
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child("~/tally"),
                    ),
                ),
            )
            .child(div().flex_1())
            // Search global — membuka palette pencarian (Ctrl+K)
            .child(
                div()
                    .id("global-search")
                    .flex()
                    .items_center()
                    .gap_2()
                    .w(px(320.0))
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(t.panel_bg))
                    .border_1()
                    .border_color(rgb(t.border))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(t.text_faint)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_search(window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child("Search all notes…"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .px_1()
                            .rounded_sm()
                            .border_1()
                            .border_color(rgb(t.border))
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child("Ctrl K"),
                    ),
            )
            .child(div().flex_1())
            .child(toggle)
            .child(
                div()
                    .id("new-note")
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(t.accent))
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.88))
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.on_accent))
                    .on_click(cx.listener(|this, _, _, _| {
                        this.state.add_note(crate::features::vault::note::Status::Backlog);
                        this.state.set_view(View::Board);
                    }))
                    .child("+ New note"),
            )
    }
}

//! Board Kanban: satu kolom per status, kartu di dalamnya
//! **dikelompokkan per project/group** dengan group header.
//! Kolom adalah drop target drag-and-drop.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, DragMoveEvent, Hsla, div, ease_in_out, prelude::*, px, rgb,
};

use crate::app::TallyApp;
use crate::features::vault::note::Status;
use crate::features::board::card::NoteDrag;
use crate::shared::theme::ThemePalette;
use crate::shared::ui::dot;

impl TallyApp {
    pub fn render_board(&self, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let visible_count = self.state.visible_count();
        // Board bersifat per-project bila sebuah project sedang difilter:
        // judulnya nama project, dan group header di kolom tidak diperlukan.
        let board_title = self
            .state
            .project_filter
            .clone()
            .unwrap_or_else(|| "Board".to_string());
        let board_subtitle = if self.state.project_filter.is_some() {
            format!("{visible_count} notes · drag cards between columns")
        } else {
            format!("{visible_count} notes · grouped by project · drag cards between columns")
        };

        let mut heading = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_size(px(t.font_title)).line_height(px(t.font_title_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text))
                    .child(board_title),
            )
            .child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(board_subtitle),
            )
            .child(div().flex_1());

        if let Some(project) = &self.state.project_filter {
            heading = heading.child(filter_chip(&format!("Project: {project}"), "clear-project", t, cx));
        }
        if let Some(tag) = &self.state.tag_filter {
            heading = heading.child(filter_chip(&format!("Tag: #{tag}"), "clear-tag", t, cx));
        }

        let mut columns = div()
            .id("board-cols")
            .flex()
            .flex_row()
            .gap_3()
            .px_5()
            .pb_5()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll();

        for (ix, status) in Status::ALL.into_iter().enumerate() {
            columns = columns.child(self.render_column(status, ix, cx));
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(div().px_5().pt_4().pb_3().child(heading))
            .child(columns)
    }

    fn render_column(
        &self,
        status: Status,
        ix: usize,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let t = self.state.palette();
        let notes = self.state.notes_in_status(status);
        let count = notes.len();

        let mut body = div()
            .id(("column-body", ix))
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px_2()
            .pb_2()
            .on_drop(cx.listener(move |this, drag: &NoteDrag, _, _| {
                this.state.move_note(drag.note_id, status);
            }))
            // Tandai kolom ini sebagai drop target aktif (highlight animasi),
            // dan hentikan propagasi agar root tidak menghapusnya.
            .on_drag_move(
                cx.listener(move |this, _event: &DragMoveEvent<NoteDrag>, _, cx| {
                    this.state.drag_over = Some(status);
                    cx.stop_propagation();
                }),
            );

        if notes.is_empty() {
            body = body.child(
                div()
                    .p_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(t.border))
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child("Tidak ada kartu — drop di sini atau tekan +"),
            );
        }

        // Group header muncul setiap kali project berubah (notes sudah
        // terurut per project dari AppState::notes_in_status).
        let mut current_project: Option<String> = None;
        for note in &notes {
            if self.state.project_filter.is_none()
                && current_project.as_deref() != Some(note.project.as_str())
            {
                current_project = Some(note.project.clone());
                let group_count = notes.iter().filter(|n| n.project == note.project).count();
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .mt_1()
                        .child(dot(
                            t.project_color_by_index(self.state.project_color_index(&note.project)),
                        ))
                        .child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text_muted))
                                .child(note.project.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(group_count.to_string()),
                        ),
                );
            }
            body = body.child(self.render_card(note, cx));
        }

        let highlighted = self.state.drag_over == Some(status);

        let column = div()
            .flex()
            .flex_col()
            .w(px(288.0))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .rounded_xl()
            .bg(rgb(t.panel_bg))
            .border_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_3()
                    .child(dot(t.status_color(status)))
                    .child(
                        div()
                            .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .child(status.label()),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .bg(rgb(t.card_bg))
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_muted))
                            .child(count.to_string()),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .id(("add-note", ix))
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded_md()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(t.card_hover)))
                            .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                            .text_color(rgb(t.text_muted))
                            .on_click(cx.listener(move |this, _, _, _| {
                                this.state.add_note(status);
                            }))
                            .child("+"),
                    ),
            )
            .child(body);

        if highlighted && !self.state.settings.reduce_motion {
            // Border accent menyala bertahap 180ms saat kartu melintas.
            let accent = t.accent;
            column
                .with_animation(
                    ("col-glow", ix),
                    Animation::new(Duration::from_millis(180)).with_easing(ease_in_out),
                    move |el, delta| el.border_color(Hsla::from(rgb(accent)).opacity(delta)),
                )
                .into_any_element()
        } else if highlighted {
            column.border_color(rgb(t.accent)).into_any_element()
        } else {
            column.into_any_element()
        }
    }
}

fn filter_chip(
    label: &str,
    id: &'static str,
    t: ThemePalette,
    cx: &mut gpui::Context<TallyApp>,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_0p5()
        .rounded_full()
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.card_bg))
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(t.accent)))
        .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
        .text_color(rgb(t.text_muted))
        .on_click(cx.listener(move |this, _, _, _| {
            if id == "clear-project" {
                this.state.project_filter = None;
            } else {
                this.state.tag_filter = None;
            }
        }))
        .child(label.to_string())
        .child(div().text_color(rgb(t.text_faint)).child("×"))
}

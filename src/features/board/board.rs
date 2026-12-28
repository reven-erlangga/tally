//! Kanban task flow di dalam Dashboard: satu kolom per status, kartu di
//! dalamnya **dikelompokkan per project/group** dengan group header.
//! Kolom adalah drop target drag-and-drop. Ringkasan dashboard (KPI,
//! progres project, chart status, riwayat aktivitas) ada di
//! `features::dashboard`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, DragMoveEvent, Hsla, div, ease_in_out, prelude::*, px, rgb,
};

use crate::app::TallyApp;
use crate::features::vault::note::{Note, Status};
use crate::features::board::card::NoteDrag;
use crate::shared::ui::dot;

impl TallyApp {
    /// Halaman kanban saja (klik proyek/tag/All Notes/New note): tanpa
    /// chart dan tanpa kartu ringkasan — itu hanya milik Dashboard.
    /// Judulnya nama proyek terfilter, atau "All Notes" bila tak terfilter.
    pub fn render_kanban(&self, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let (done, total) = self.state.visible_progress();
        let pct = if total == 0 {
            0
        } else {
            (done as f32 / total as f32 * 100.0).round() as usize
        };
        let title = self
            .state
            .project_filter
            .clone()
            .unwrap_or_else(|| s.all_notes.to_string());
        let subtitle = s
            .dashboard_subtitle_single
            .replace("{n}", &self.state.visible_count().to_string())
            .replace("{pct}", &pct.to_string());

        let mut heading = div()
            .flex()
            .items_center()
            .gap_3()
            .when(t.rtl, |this| this.flex_row_reverse())
            .child(
                div()
                    .text_size(px(t.font_title))
                    .line_height(px(t.font_title_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(subtitle),
            )
            .child(div().flex_1());

        if let Some(project) = &self.state.project_filter {
            heading = heading.child(crate::features::dashboard::filter_chip(
                &s.project_chip.replace("{name}", project),
                "clear-project",
                t,
                cx,
            ));
        }
        if let Some(tag) = &self.state.tag_filter {
            heading = heading.child(crate::features::dashboard::filter_chip(
                &s.tag_chip.replace("{name}", tag),
                "clear-tag",
                t,
                cx,
            ));
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(div().px_5().pt_4().pb_2().child(heading))
            .child(self.render_task_flow(cx))
    }

    /// Bagian "Task flow" di Dashboard: judul seksi + empat kolom status.
    pub fn render_task_flow(&self, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let grouped_columns = self.state.grouped_columns();

        let mut columns = div()
            .id("board-cols")
            .flex()
            .flex_row()
            .when(t.rtl, |this| this.flex_row_reverse())
            .gap_3()
            .px_5()
            .pb_4()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll()
            .when(self.state.modal_open(), |this| this.overflow_hidden());

        for (ix, status) in Status::ALL.into_iter().enumerate() {
            columns = columns.child(self.render_column(status, ix, &grouped_columns[ix], cx));
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_5()
                    .pt_1()
                    .pb_2()
                    .when(t.rtl, |this| this.flex_row_reverse())
                    .child(
                        div()
                            .text_size(px(t.font_body_sm))
                            .line_height(px(t.font_body_sm_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .child(s.dashboard_tasks_title),
                    )
                    .child(
                        div()
                            .text_size(px(t.font_caption))
                            .line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child(s.dashboard_tasks_desc),
                    ),
            )
            .child(columns)
    }

    fn render_column(
        &self,
        status: Status,
        ix: usize,
        groups: &[(String, Vec<&Note>)],
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let count: usize = groups.iter().map(|g| g.1.len()).sum();

        let mut body = div()
            .id(("column-body", ix))
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(self.state.modal_open(), |this| this.overflow_hidden())
            .px_2()
            .pb_2();

        if count == 0 {
            body = body.child(
                div()
                    .p_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(t.border))
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(s.kanban_empty_hint),
            );
        }

        // Group header per project (tidak ditampilkan pada board satu project).
        for (project_name, group_notes) in groups {
            if self.state.project_filter.is_none() {
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .mt_1()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .child(dot(t.project_color_by_index(
                            self.state.project_color_index(project_name),
                        )))
                        .child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text_muted))
                                .child(project_name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(group_notes.len().to_string()),
                        ),
                );
            }
            for &note in group_notes {
                body = body.child(self.render_card(note, cx));
            }
        }

        let highlighted = self.state.drag_over == Some(status);
        let highlight_gen = self.state.drag_highlight_gen[ix];

        let header = div()
            .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_3()
                    .when(t.rtl, |this| this.flex_row_reverse())
                    .child(dot(t.status_color(status)))
                    .child(
                        div()
                            .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .child(s.status_label(status)),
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
                    );

        // Outline drop-target: border accent 2px di atas border kolom biasa,
        // fade-in saat kartu masuk kolom dan fade-out saat meninggalkannya.
        // Animasi dikunci generation per kolom agar selalu bermain ulang
        // pada setiap transisi masuk/keluar.
        let inner = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .m(px(-1.0))
            .rounded_xl()
            .border_2()
            .border_color(Hsla::default())
            .child(header)
            .child(body);

        let inner = if highlight_gen == 0 {
            inner.into_any_element()
        } else if self.state.settings.reduce_motion {
            inner
                .border_color(if highlighted {
                    Hsla::from(rgb(t.accent))
                } else {
                    Hsla::default()
                })
                .into_any_element()
        } else {
            let accent = t.accent;
            let from_bg = t.panel_bg;
            let to_bg = t.card_hover;
            inner
                .with_animation(
                    ("col-outline", ix * 1_000_000 + highlight_gen as usize),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                    move |el, delta| {
                        let a = outline_alpha(highlighted, delta);
                        el.border_color(Hsla::from(rgb(accent)).opacity(a))
                            .bg(lerp_hex(from_bg, to_bg, a))
                    },
                )
                .into_any_element()
        };

        div()
            .id(("column", ix))
            .debug_selector(move || format!("column-{ix}"))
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
            // Seluruh kolom (header + daftar kartu) adalah drop target.
            .on_drop(cx.listener(move |this, drag: &NoteDrag, _, cx| {
                this.finish_drag(cx);
                this.state.move_note(drag.note_id, status);
                cx.notify();
            }))
            // Drag-move GPUI dipanggil ke semua elemen berlistener; cek
            // bounds agar hanya kolom di bawah kursor yang menyala.
            .on_drag_move(
                cx.listener(move |this, event: &DragMoveEvent<NoteDrag>, _, cx| {
                    this.handle_column_drag_move(
                        ix,
                        status,
                        event.bounds,
                        event.event.position,
                        cx,
                    );
                }),
            )
            .child(inner)
    }
}

/// Alpha outline kolom pada progress animasi `delta`: fade-in menuju 1
/// saat drag masuk kolom, fade-out menuju 0 saat meninggalkannya.
fn outline_alpha(highlighted: bool, delta: f32) -> f32 {
    if highlighted {
        delta
    } else {
        1.0 - delta
    }
}

/// Interpolasi warna hex untuk tint background outline kolom.
fn lerp_hex(from: u32, to: u32, t: f32) -> Hsla {
    let mix = |shift: u32| -> u32 {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        (a + (b - a) * t).round() as u32
    };
    Hsla::from(rgb((mix(16) << 16) | (mix(8) << 8) | mix(0)))
}

#[cfg(test)]
mod tests {
    use super::outline_alpha;

    #[test]
    fn highlighted_column_fades_in() {
        assert_eq!(outline_alpha(true, 0.0), 0.0);
        assert_eq!(outline_alpha(true, 0.5), 0.5);
        assert_eq!(outline_alpha(true, 1.0), 1.0);
    }

    #[test]
    fn unhighlighted_column_fades_out() {
        assert_eq!(outline_alpha(false, 0.0), 1.0);
        assert_eq!(outline_alpha(false, 0.5), 0.5);
        assert_eq!(outline_alpha(false, 1.0), 0.0);
    }

    #[test]
    fn alpha_is_monotonic_in_both_phases() {
        let in_values: Vec<f32> = (0..=10).map(|i| outline_alpha(true, i as f32 / 10.0)).collect();
        assert!(in_values.windows(2).all(|w| w[0] < w[1]));
        let out_values: Vec<f32> = (0..=10).map(|i| outline_alpha(false, i as f32 / 10.0)).collect();
        assert!(out_values.windows(2).all(|w| w[0] > w[1]));
    }
}

//! Sidebar gaya referensi (Spotify): Dashboard di grup atas (pencarian
//! global lewat header/Ctrl+K), section Library (All Notes), section
//! Projects (dengan tombol + untuk project baru), section Tags,
//! dan Settings terpin di paling bawah.
//!
//! Spesifikasi visual baris: tinggi 38px, padding horizontal 12px
//! di dalam kontainer px-2, slot ikon 22px (ikon SVG 18px),
//! label 14px, count 12px rata kanan. Item aktif: pill
//! `card_hover` + accent bar 4×20px di tepi kiri luar. Label
//! section 13px Title Case muted, sejajar dengan kolom ikon.

use gpui::{AnyElement, Context, Hsla, SharedString, Window, div, prelude::*, px, rgb};
use gpui_icons::{LucideIcon, lucide};

use crate::app::TallyApp;
use crate::app::state::View;
use crate::shared::theme::ThemePalette;

impl TallyApp {
    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let total = self.state.notes.len();
        let no_filter = self.state.project_filter.is_none() && self.state.tag_filter.is_none();
        let on_dashboard = self.state.view == View::Dashboard;
        let on_kanban = self.state.view == View::Kanban;

        // --- Grup atas: Board (pencarian global ada di header / Ctrl+K)
        let mut top = div().flex().flex_col().gap_1().px_2().pt_2();
        top = top.child(self.sidebar_row(
            ("nav-home", 0),
            icon(LucideIcon::House, if on_dashboard && no_filter { rgb(t.text).into() } else { rgb(t.text_muted).into() }, t.font_body * 1.3),
            s.dashboard,
            None,
            on_dashboard && no_filter,
            t,
            cx,
            |this, _, _| {
                this.state.project_filter = None;
                this.state.tag_filter = None;
                this.state.set_view(View::Dashboard);
            },
        ));

        // --- Library: All Notes + projects (folders)
        let mut library = div().flex().flex_col().gap_1().px_2();
        library = library.child(self.sidebar_row(
            ("nav-all-notes", 0),
            icon(LucideIcon::FileText, if no_filter && on_kanban { rgb(t.text).into() } else { rgb(t.text_muted).into() }, t.font_body * 1.3),
            s.all_notes,
            Some(total),
            no_filter && on_kanban,
            t,
            cx,
            |this, _, _| {
                this.state.project_filter = None;
                this.state.tag_filter = None;
                this.state.set_view(View::Kanban);
            },
        ));
        // --- Projects: folder per project, label section punya tombol +
        let mut projects = div().flex().flex_col().gap_1().px_2();
        for (ix, (name, count, color_ix)) in self.state.projects().into_iter().enumerate() {
            let active = self.state.project_filter.as_deref() == Some(name.as_str());
            let click_name = name.clone();
            let project_icon = icon(
                self.state.project_icon(&name),
                t.project_color_by_index(color_ix),
                t.font_body * 1.3,
            );
            projects = projects.child(self.sidebar_row(
                ("project", ix),
                project_icon,
                name,
                Some(count),
                active,
                t,
                cx,
                move |this, _, _| {
                    this.state.project_filter = if this.state.project_filter.as_deref()
                        == Some(click_name.as_str())
                    {
                        None
                    } else {
                        Some(click_name.clone())
                    };
                    // Klik proyek = kanban proyek itu saja, tanpa chart/kartu.
                    this.state.set_view(View::Kanban);
                },
            ));
        }

        // --- Tags: badge pills yang membungkus (wrap), klik untuk filter
        let mut tags = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .pl(px(20.0))
            .pr_3()
            .pb_2();
        for (ix, (name, _count)) in self.state.tags().into_iter().enumerate() {
            let active = self.state.tag_filter.as_deref() == Some(name.as_str());
            let click_name = name.clone();
            tags = tags.child(
                div()
                    .id(("tag", ix))
                    .px_2()
                    .py_0p5()
                    .rounded_full()
                    .border_1()
                    .border_color(if active { rgb(t.accent) } else { rgb(t.border) })
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(t.accent)))
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(if active { rgb(t.accent) } else { rgb(t.text_muted) })
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.state.tag_filter = if this.state.tag_filter.as_deref()
                            == Some(click_name.as_str())
                        {
                            None
                        } else {
                            Some(click_name.clone())
                        };
                        this.state.set_view(View::Kanban);
                    }))
                    .child(format!("#{name}")),
            );
        }

        let projects_label = div()
            .flex()
            .items_center()
            .pl(px(20.0))
            .pr(px(12.0))
            .pt(px(18.0))
            .pb(px(6.0))
            .child(
                div()
                    .flex_1()
                    .text_size(px(t.font_body_sm))
                    .line_height(px(t.font_body_sm_lh))
                    .text_color(rgb(t.text_muted))
                    .child(s.projects),
            )
            .child(
                div()
                    .id("new-project")
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(t.card_hover)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_project_modal(window, cx);
                    }))
                    .child(icon(LucideIcon::Plus, rgb(t.text_muted).into(), t.font_body * 1.3)),
            );

        let scroll = div()
            .id("sidebar-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(self.state.modal_open(), |this| this.overflow_hidden())
            .flex()
            .flex_col()
            .child(top)
            .child(section_label(s.library, t))
            .child(library)
            .child(projects_label)
            .child(projects)
            .child(section_label(s.tags, t))
            .child(tags);

        div()
            .w(px(260.0))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(t.sidebar_bg))
            .when(t.rtl, |this| this.border_l_1())
            .when(!t.rtl, |this| this.border_r_1())
            .border_color(rgb(t.border))
            .child(scroll)
            .child(
                div()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .p_2()
                    .child(self.sidebar_row(
                        ("nav-settings", 0),
                        icon(LucideIcon::Settings, if self.state.view == View::Settings { rgb(t.text).into() } else { rgb(t.text_muted).into() }, t.font_body * 1.3),
                        s.settings,
                        None,
                        self.state.view == View::Settings,
                        t,
                        cx,
                        |this, _, _| this.state.set_view(View::Settings),
                    )),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn sidebar_row(
        &self,
        id: (&'static str, usize),
        icon: AnyElement,
        label: impl Into<SharedString>,
        count: Option<usize>,
        active: bool,
        t: ThemePalette,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let label: SharedString = label.into();
        let mut row = div()
            .id(id)
            .relative()
            .flex()
            .items_center()
            .gap_3()
            .when(t.rtl, |this| this.flex_row_reverse())
            .h(px(38.0))
            .px_3()
            .rounded_lg()
            .cursor_pointer()
            .when(active, |this| this.bg(rgb(t.card_hover)))
            .hover(|style| style.bg(rgb(t.card_hover)))
            .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
            .child(
                div()
                    .w(px(t.font_body * 1.55))
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .child(icon),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(t.font_body))
                    .line_height(px(t.font_body_lh))
                    .text_color(if active { rgb(t.text) } else { rgb(t.text_muted) })
                    .child(label),
            );

        if let Some(count) = count {
            row = row.child(
                div()
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(count.to_string()),
            );
        }

        if active {
            row = row.child(
                div()
                    .absolute()
                    .when(t.rtl, |this| this.right(px(-7.0)))
                    .when(!t.rtl, |this| this.left(px(-7.0)))
                    .top(px(9.0))
                    .w(px(4.0))
                    .h(px(20.0))
                    .rounded_full()
                    .bg(rgb(t.accent)),
            );
        }

        row
    }
}

/// Ikon Lucide dengan ukuran proporsional terhadap skala font tema
/// (dipanggil dengan `t.font_body * 1.3` ≈ 18px pada ukuran normal).
fn icon(icon: LucideIcon, color: Hsla, size: f32) -> AnyElement {
    lucide(icon)
        .size(px(size))
        .text_color(color)
        .into_any_element()
}

fn section_label(label: &str, t: ThemePalette) -> impl IntoElement {
    div()
        .px(px(20.0))
        .pt(px(18.0))
        .pb(px(6.0))
        .when(t.rtl, |this| this.text_right())
        .text_size(px(t.font_body_sm))
        .line_height(px(t.font_body_sm_lh))
        .text_color(rgb(t.text_muted))
        .child(label.to_string())
}

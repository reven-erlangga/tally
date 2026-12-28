//! Halaman Dashboard: ringkasan proyek (KPI, progres penyelesaian per
//! project, chart status, riwayat aktivitas) memakai komponen GPUI Kit
//! (`Progress`, `ProgressCircle`, `PieChart`, `GroupBox`), lalu alur tugas
//! kanban di bagian bawah agar drag-and-drop tetap tersedia.

use gpui::{
    AnyElement, Context, Hsla, IntoElement, ParentElement, SharedString, Styled, div, prelude::*,
    px, rgb,
};
use gpui_kit::component::{Sizable, chart::PieChart, progress::ProgressCircle};

use gpui_icons::lucide;

use crate::app::TallyApp;
use crate::app::state::{ProjectSummary, View};
use crate::features::vault::activity::{Activity, ActivityKind};
use crate::features::vault::note::Status;
use crate::shared::i18n::Strings;
use crate::shared::project_icons;
use crate::shared::theme::ThemePalette;
use crate::shared::ui::dot;

#[derive(Clone, Copy)]
struct StatusSlice {
    status: Status,
    count: usize,
}

impl TallyApp {
    pub fn render_dashboard(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let reduce_motion = self.state.settings.reduce_motion;

        let visible_count = self.state.visible_count();
        let (done, total) = self.state.visible_progress();
        let pct = percent(done, total);
        let status_counts = self.state.visible_status_counts();
        let summaries = self.state.project_summaries();
        let projects_with_notes = summaries.iter().filter(|p| p.total > 0).count();

        let subtitle = if self.state.project_filter.is_some() {
            s.dashboard_subtitle_single
                .replace("{n}", &visible_count.to_string())
                .replace("{pct}", &format!("{pct:.0}"))
        } else {
            s.dashboard_subtitle_grouped
                .replace("{n}", &visible_count.to_string())
                .replace("{p}", &summaries.len().to_string())
                .replace("{pct}", &format!("{pct:.0}"))
        };

        // --- Heading: judul Dashboard, subtitle ringkasan, chip filter aktif.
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
                    .child(s.dashboard),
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
            heading = heading.child(filter_chip(
                &s.project_chip.replace("{name}", project),
                "clear-project",
                t,
                cx,
            ));
        }
        if let Some(tag) = &self.state.tag_filter {
            heading = heading.child(filter_chip(
                &s.tag_chip.replace("{name}", tag),
                "clear-tag",
                t,
                cx,
            ));
        }
        let header = div().px_5().pt_4().pb_3().child(heading);

        // --- KPI row.
        let kpis = div()
            .flex()
            .flex_row()
            .when(t.rtl, |this| this.flex_row_reverse())
            .gap_3()
            .px_5()
            .pb_3()
            .child(kpi_progress_card(t, s, pct, done, total))
            .child(kpi_number_card(
                "kpi-notes",
                t,
                s.dashboard_stat_notes,
                visible_count,
                &s.dashboard_stat_backlog_sub
                    .replace("{n}", &status_counts[Status::Backlog.idx()].to_string()),
            ))
            .child(kpi_number_card(
                "kpi-projects",
                t,
                s.dashboard_stat_projects,
                summaries.len(),
                &s.dashboard_stat_with_notes_sub
                    .replace("{n}", &projects_with_notes.to_string()),
            ))
            .child(kpi_number_card(
                "kpi-in-progress",
                t,
                s.dashboard_stat_in_progress,
                status_counts[Status::InProgress.idx()],
                &s.dashboard_stat_active_sub.replace(
                    "{n}",
                    &status_counts[Status::Todo.idx()].to_string(),
                ),
            ));

        // --- Projects / Status / Activity row.
        let projects_card = self.render_projects_card(&summaries, t, s, cx);
        let status_card = render_status_card(t, s, &status_counts, total, reduce_motion);

        let activities = self.state.recent_activities(10);
        let activity_body: AnyElement = if activities.is_empty() {
            div()
                .text_size(px(t.font_caption))
                .line_height(px(t.font_caption_lh))
                .text_color(rgb(t.text_faint))
                .child(s.dashboard_activity_empty)
                .into_any_element()
        } else {
            let mut list = div()
                .id("dash-activity-list")
                .h(px(142.0))
                .overflow_y_scroll()
                .when(self.state.modal_open(), |this| this.overflow_hidden())
                .flex()
                .flex_col()
                .gap_2()
                .when(t.rtl, |this| this.pr_1())
                .when(!t.rtl, |this| this.pr_1());
            for (ix, activity) in activities.iter().enumerate() {
                let color = t.project_color_by_index(
                    self.state.project_color_index(&activity.project),
                );
                list = list.child(activity_row(ix, activity, color, s, t));
            }
            list.into_any_element()
        };
        let activity_card = card("dash-activity", t)
            .flex_1()
            .min_w_0()
            .h(px(236.0))
            .child(section_heading(
                t,
                s.dashboard_activity_title,
                s.dashboard_activity_desc,
            ))
            .child(activity_body);

        let summary_row = div()
            .flex()
            .flex_row()
            .when(t.rtl, |this| this.flex_row_reverse())
            .items_start()
            .gap_3()
            .px_5()
            .pb_3()
            .child(projects_card)
            .child(status_card)
            .child(activity_card);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(header)
            .child(kpis)
            .child(summary_row)
            .child(self.render_task_flow(cx))
    }

    fn render_projects_card(
        &self,
        summaries: &[ProjectSummary],
        t: ThemePalette,
        s: &'static Strings,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body: AnyElement = if summaries.is_empty() {
            div()
                .text_size(px(t.font_caption))
                .line_height(px(t.font_caption_lh))
                .text_color(rgb(t.text_faint))
                .child(s.dashboard_no_projects)
                .into_any_element()
        } else {
            let mut list = div()
                .id("dash-projects-list")
                .h(px(142.0))
                .overflow_y_scroll()
                .when(self.state.modal_open(), |this| this.overflow_hidden())
                .flex()
                .flex_col()
                .gap_2p5()
                .when(t.rtl, |this| this.pr_1())
                .when(!t.rtl, |this| this.pr_1());
            for (ix, project) in summaries.iter().enumerate() {
                let color = t.project_color_by_index(project.color_index);
                let click_name = project.name.clone();
                let active = self.state.project_filter.as_deref() == Some(project.name.as_str());
                list = list.child(
                    div()
                        .id(("project-summary", ix))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.project_filter = if this
                                .state
                                .project_filter
                                .as_deref()
                                == Some(click_name.as_str())
                            {
                                None
                            } else {
                                Some(click_name.clone())
                            };
                            this.state.tag_filter = None;
                            // Proyek yang diklik membuka kanbannya saja —
                            // chart & kartu hanya ada di Dashboard global.
                            this.state.set_view(View::Kanban);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .when(t.rtl, |this| this.flex_row_reverse())
                                .child(
                                    lucide(project_icons::icon_at(project.icon_index))
                                        .size(px(18.0))
                                        .text_color(color),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(t.font_body_sm))
                                        .line_height(px(t.font_body_sm_lh))
                                        .font_weight(if active {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::MEDIUM
                                        })
                                        .text_color(if active {
                                            rgb(t.text)
                                        } else {
                                            rgb(t.text_muted)
                                        })
                                        .child(project.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(t.font_caption))
                                        .line_height(px(t.font_caption_lh))
                                        .text_color(rgb(t.text_faint))
                                        .child(
                                            s.dashboard_project_notes
                                                .replace("{done}", &project.done.to_string())
                                                .replace("{total}", &project.total.to_string()),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(t.font_caption))
                                        .line_height(px(t.font_caption_lh))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(rgb(t.text))
                                        .child(project.percent_label()),
                                ),
                        ),
                );
            }
            list.into_any_element()
        };

        card("dash-projects", t)
            .flex_1()
            .min_w_0()
            .h(px(236.0))
            .child(section_heading(
                t,
                s.dashboard_projects_title,
                s.dashboard_projects_desc,
            ))
            .child(body)
            .into_any_element()
    }
}

fn percent(done: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        done as f32 / total as f32 * 100.0
    }
}

/// Kartu KPI untuk persentase penyelesaian keseluruhan (ProgressCircle).
fn kpi_progress_card(
    t: ThemePalette,
    s: &'static Strings,
    pct: f32,
    done: usize,
    total: usize,
) -> impl IntoElement {
    card("kpi-progress", t)
        .flex_1()
        .min_w_0()
        .h(px(96.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .when(t.rtl, |this| this.flex_row_reverse())
                .child(
                    ProgressCircle::new("dash-overall-progress")
                        .value(pct)
                        .color(rgb(t.accent))
                        .with_size(px(54.0))
                        .child(
                            div()
                                .text_size(px(t.font_caption))
                                .line_height(px(t.font_caption_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text))
                                .child(format!("{pct:.0}%")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(t.font_body_sm))
                                .line_height(px(t.font_body_sm_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text))
                                .child(s.dashboard_stat_progress),
                        )
                        .child(
                            div()
                                .text_size(px(t.font_caption))
                                .line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(
                                    s.dashboard_stat_done_sub
                                        .replace("{done}", &done.to_string())
                                        .replace("{total}", &total.to_string()),
                                ),
                        ),
                ),
        )
}

/// Kartu KPI angka besar (Notes / Projects / In progress).
fn kpi_number_card(
    id: &'static str,
    t: ThemePalette,
    label: &'static str,
    value: usize,
    sub: &str,
) -> impl IntoElement {
    card(id, t)
        .flex_1()
        .min_w_0()
        .h(px(96.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .when(t.rtl, |this| this.flex_row_reverse())
                .child(
                    div()
                        .text_size(px(t.font_display))
                        .line_height(px(t.font_display_lh))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(t.text))
                        .child(value.to_string()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(t.font_body_sm))
                                .line_height(px(t.font_body_sm_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text))
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(t.font_caption))
                                .line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(sub.to_string()),
                        ),
                ),
        )
}

fn render_status_card(
    t: ThemePalette,
    s: &'static Strings,
    counts: &[usize; 4],
    total: usize,
    reduce_motion: bool,
) -> impl IntoElement {
    let mut slices: Vec<StatusSlice> = Status::ALL
        .into_iter()
        .map(|status| StatusSlice {
            status,
            count: counts[status.idx()],
        })
        .filter(|slice| slice.count > 0)
        .collect();

    let chart: AnyElement = if slices.is_empty() {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(t.font_caption))
            .line_height(px(t.font_caption_lh))
            .text_color(rgb(t.text_faint))
            .child("—")
            .into_any_element()
    } else {
        slices.shrink_to_fit();
        PieChart::new(slices)
            .id("dash-status-pie")
            .value(|d: &StatusSlice| d.count as f32)
            .color(move |d: &StatusSlice| t.status_color(d.status))
            .inner_radius_ratio(0.62)
            .pad_angle(0.03)
            .outer_radius(50.0)
            .tooltip_name(move |d: &StatusSlice| SharedString::from(s.status_label(d.status)))
            .appear(!reduce_motion)
            .accessibility_label(SharedString::from(s.dashboard_status_title))
            .into_any_element()
    };

    let mut legend = div()
        .flex()
        .flex_col()
        .gap_2()
        .flex_1()
        .min_w_0();
    for status in Status::ALL {
        let count = counts[status.idx()];
        let share = percent(count, total);
        legend = legend.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when(t.rtl, |this| this.flex_row_reverse())
                .child(dot(t.status_color(status)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(t.font_caption))
                        .line_height(px(t.font_caption_lh))
                        .text_color(rgb(t.text_muted))
                        .child(s.status_label(status)),
                )
                .child(
                    div()
                        .text_size(px(t.font_caption))
                        .line_height(px(t.font_caption_lh))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(t.text))
                        .child(count.to_string()),
                )
                .child(
                    div()
                        .w(px(34.0))
                        .text_right()
                        .text_size(px(t.font_micro))
                        .line_height(px(t.font_micro_lh))
                        .text_color(rgb(t.text_faint))
                        .child(format!("{share:.0}%")),
                ),
        );
    }

    card("dash-status", t)
        .flex_1()
        .min_w_0()
        .h(px(236.0))
        .child(section_heading(
            t,
            s.dashboard_status_title,
            s.dashboard_status_desc,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .when(t.rtl, |this| this.flex_row_reverse())
                .h(px(142.0))
                .child(
                    div()
                        .debug_selector(|| "dash-status-chart".to_string())
                        .relative()
                        .w(px(132.0))
                        .h(px(132.0))
                        .flex_shrink_0()
                        .child(chart),
                )
                .child(legend),
        )
}

fn activity_row(
    ix: usize,
    activity: &Activity,
    color: Hsla,
    s: &'static Strings,
    t: ThemePalette,
) -> impl IntoElement {
    div()
        .id(("activity-row", ix))
        .flex()
        .items_start()
        .gap_2()
        .when(t.rtl, |this| this.flex_row_reverse())
        .child(div().mt_0p5().child(dot(color)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(t.font_caption))
                        .line_height(px(t.font_caption_lh))
                        .text_color(rgb(t.text))
                        .child(activity_text(activity, s)),
                )
                .child(
                    div()
                        .text_size(px(t.font_micro))
                        .line_height(px(t.font_micro_lh))
                        .text_color(rgb(t.text_faint))
                        .child(format!(
                            "{} · {}",
                            activity.project,
                            activity_time(&activity.at, s)
                        )),
                ),
        )
}

fn activity_text(activity: &Activity, s: &'static Strings) -> String {
    let status = |status: Option<Status>| {
        status
            .map(|status| s.status_label(status))
            .unwrap_or_default()
    };
    match activity.kind {
        ActivityKind::Created => s
            .activity_created
            .replace("{note}", &activity.note)
            .replace("{project}", &activity.project),
        ActivityKind::Completed => s
            .activity_completed
            .replace("{note}", &activity.note)
            .replace("{project}", &activity.project),
        ActivityKind::Moved => s
            .activity_moved
            .replace("{note}", &activity.note)
            .replace("{from}", status(activity.from))
            .replace("{to}", status(activity.to)),
        ActivityKind::ProjectCreated => s
            .activity_project_created
            .replace("{project}", &activity.project),
        ActivityKind::TaskDone => s
            .activity_task_done
            .replace("{note}", &activity.note),
        ActivityKind::TaskReopened => s
            .activity_task_reopened
            .replace("{note}", &activity.note),
        ActivityKind::Edited => s.activity_edited.replace("{note}", &activity.note),
    }
}

/// Terjemahkan label waktu relatif ringkas ("now", "2h ago", "1d ago")
/// mengikuti katalog bahasa aktif.
fn activity_time(at: &str, s: &'static Strings) -> String {
    let at = at.trim();
    if at == "now" {
        return s.time_now.to_string();
    }
    if let Some(split) = at.find(|c: char| !c.is_ascii_digit()) {
        if let Ok(number) = at[..split].parse::<u32>() {
            let unit = at[split..].chars().next();
            let template = match unit {
                Some('m') => Some(s.time_minutes_ago),
                Some('h') => Some(s.time_hours_ago),
                Some('d') => Some(s.time_days_ago),
                Some('w') => Some(s.time_weeks_ago),
                _ => None,
            };
            if let Some(template) = template {
                return template.replace("{n}", &number.to_string());
            }
        }
    }
    at.to_string()
}

fn section_heading(t: ThemePalette, title: &'static str, desc: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .when(t.rtl, |this| this.text_right())
        .child(
            div()
                .text_size(px(t.font_body_sm))
                .line_height(px(t.font_body_sm_lh))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(t.text))
                .child(title),
        )
        .child(
            div()
                .text_size(px(t.font_caption))
                .line_height(px(t.font_caption_lh))
                .text_color(rgb(t.text_faint))
                .child(desc),
        )
}

/// Kartu standar dashboard: container bergaya palet Tally (panel + border
/// tipis). GPUI Kit tidak menyediakan komponen Card khusus — pola ini sama
/// dengan kolom kanban — sedangkan chart/progress memakai komponen kit.
fn card(id: &'static str, t: ThemePalette) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || format!("dash-card-{id}"))
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_lg()
        .bg(rgb(t.panel_bg))
        .border_1()
        .border_color(rgb(t.border))
}

pub(crate) fn filter_chip(
    label: &str,
    id: &'static str,
    t: ThemePalette,
    cx: &mut Context<TallyApp>,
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
        .text_size(px(t.font_caption))
        .line_height(px(t.font_caption_lh))
        .text_color(rgb(t.text_muted))
        .on_click(cx.listener(move |this, _, _, cx| {
            if id == "clear-project" {
                this.state.project_filter = None;
            } else {
                this.state.tag_filter = None;
            }
            cx.notify();
        }))
        .child(label.to_string())
        .child(div().text_color(rgb(t.text_faint)).child("×"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::i18n::Language;

    #[test]
    fn activity_text_localizes_moved_status_and_time() {
        let s = crate::shared::i18n::resolve(Language::Indonesian);
        let activity = Activity {
            kind: ActivityKind::Moved,
            note: "Riset".to_string(),
            project: "tally".to_string(),
            from: Some(Status::Todo),
            to: Some(Status::Done),
            at: "2h ago".to_string(),
        };
        let text = activity_text(&activity, s);
        assert!(text.contains("Riset"), "{text}");
        assert!(text.contains("Selesai"), "{text}");
        assert!(text.contains("Todo"), "{text}");
        assert_eq!(activity_time("now", s), "baru saja");
        assert_eq!(activity_time("2h ago", s), "2 jam lalu");
        assert_eq!(activity_time("1d ago", s), "1 hari lalu");
        assert_eq!(activity_time("1w ago", s), "1 minggu lalu");
    }

    #[gpui::test]
    fn dashboard_status_chart_has_size(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| gpui_kit::init(cx));
        let (_view, cx) = cx.add_window_view(|_, cx| {
            let mut settings = crate::app::settings::Settings::default();
            settings.reduce_motion = true;
            crate::app::TallyApp::new(
                crate::app::state::AppState::new(
                    crate::features::vault::data::seed_notes(),
                    settings,
                    true,
                ),
                cx,
            )
        });
        let chart = cx.debug_bounds("dash-status-chart").expect("chart container");
        let _card_el = cx.debug_bounds("dash-card-dash-status").expect("status card");
        let _kpi = cx.debug_bounds("dash-card-kpi-progress").expect("kpi card");
        assert!(chart.size.width.as_f32() > 100.0, "{chart:?}");
        assert!(chart.size.height.as_f32() > 100.0, "{chart:?}");
    }

    #[test]
    fn percent_handles_empty_and_partial() {
        assert_eq!(percent(0, 0), 0.0);
        assert_eq!(percent(1, 2), 50.0);
        assert_eq!(percent(3, 3), 100.0);
    }
    #[test]
    fn dashboard_status_chart_paints_its_slices() {
        // Screenshot headless dashboard: cincin status harus benar-benar
        // terpaint (bukan hanya legend). Area chart di window 1280x900
        // berada di kartu status (kartu kedua di baris ringkasan).
        let text_system: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("DejaVu Sans"));
        let mut cx = gpui::HeadlessAppContext::with_platform(
            text_system,
            std::sync::Arc::new(crate::CombinedAssets),
            || gpui_platform::current_headless_renderer(),
        );
        cx.update(|cx| gpui_kit::init(cx));
        let mut settings = crate::app::settings::Settings::default();
        settings.reduce_motion = true;
        let view = cx
            .open_window(gpui::size(px(1280.0), px(900.0)), |_, cx| {
                cx.new(|cx| {
                    crate::app::TallyApp::new(
                        crate::app::state::AppState::new(
                            crate::features::vault::data::seed_notes(),
                            settings,
                            true,
                        ),
                        cx,
                    )
                })
            })
            .expect("window dashboard");
        let handle: gpui::AnyWindowHandle = view.into();
        cx.run_until_parked();
        let img = cx.capture_screenshot(handle).expect("screenshot dashboard");
        let scale = img.width() as f32 / 1280.0;
        // Warna Todo (sky) di dalam kotak chart: jauh dari dot legend/kolom
        // (legend mulai di x logis ~774, kotak berhenti di 745).
        let mut todo_px = 0usize;
        let (x0, y0, x1, y1) = (635.0f32, 285.0f32, 750.0f32, 410.0f32);
        for y in (y0 * scale) as u32..(y1 * scale) as u32 {
            for x in (x0 * scale) as u32..(x1 * scale) as u32 {
                let p = img.get_pixel(x, y).0;
                if (p[0] as i32 - 0x38).abs() <= 25
                    && (p[1] as i32 - 0xbd).abs() <= 25
                    && (p[2] as i32 - 0xf8).abs() <= 25
                {
                    todo_px += 1;
                }
            }
        }
        assert!(
            todo_px > 1000,
            "slice Todo pada pie chart status harus terpaint: {todo_px} piksel"
        );
    }

}

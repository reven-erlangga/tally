//! Editor note: header metadata + split pane source (Markdown mentah,
//! monospace) dan preview (blok hasil `markdown::parse`).
//! Checkbox task di preview bisa diklik dan mengubah konten note.

use std::path::{Path, PathBuf};

use gpui::{PathPromptOptions, div, img, prelude::*, px, rgb};
use gpui_kit::component::{IconName, checkbox::Checkbox};

use crate::app::TallyApp;
use crate::features::vault::markdown::Block;
use crate::app::state::View;
use crate::app::settings::EditorMode;
use crate::shared::theme::ThemePalette;
use crate::shared::ui::{Button, pill};

impl TallyApp {
    pub fn render_editor(&self, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let Some(note) = self.state.selected() else {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                        .text_color(rgb(t.text_faint))
                        .child(s.select_note_hint),
                )
                .into_any();
        };

        let note_id = note.id;
        let status = note.status;
        let priority = note.priority;
        let project = note.project.clone();
        let title = note.title.clone();
        let updated = note.updated.clone();
        let due = note.due.clone();
        let tags = note.tags.clone();
        let content = note.content.clone();

        let mut meta = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_1()
            .min_w_0()
            .when(t.rtl, |this| this.flex_row_reverse());
        meta = meta
            .child(
                div()
                    .id("back-to-dashboard")
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.border))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(t.card_bg)))
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text_muted))
                    .on_click(cx.listener(|this, _, _, _| this.state.set_view(View::Dashboard)))
                    .child(s.back_to_dashboard),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(t.font_heading)).line_height(px(t.font_heading_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text))
                    .child(title),
            )
            .child(pill(s.status_label(status), t.status_color(status)))
            .child(pill(s.priority_label(priority), t.priority_color(priority)))
            .child(pill(
                &project,
                t.project_color_by_index(self.state.project_color_index(&project)),
            ))
            .child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_faint))
                    .child(s.updated_label.replace("{when}", &updated)),
            );

        if let Some(due) = &due {
            meta = meta.child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_muted))
                    .child(s.due_label.replace("{date}", due)),
            );
        }

        let tag_row = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(
                tags.iter()
                    .map(|tag| {
                        div()
                            .text_size(px(t.font_caption))
                            .line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child(format!("#{tag}"))
                            .into_any()
                    })
                    .collect::<Vec<_>>(),
            );

        let mut panes = div()
            .flex()
            .flex_row()
            .when(t.rtl, |this| this.flex_row_reverse())
            .gap_3()
            .flex_1()
            .min_h_0();
        panes = match self.state.settings.editor_mode {
            EditorMode::Split => panes
                .child(self.render_source_pane(&content))
                .child(self.render_preview_pane(&content, note_id, cx)),
            EditorMode::Source => panes.child(self.render_source_pane(&content)),
            EditorMode::Preview => panes.child(self.render_preview_pane(&content, note_id, cx)),
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .p_5()
            .child(meta)
            .child(tag_row)
            .child(self.render_block_toolbar(note_id, cx))
            .child(panes)
            .into_any()
    }

    /// Toolbar insert blok ala Notion: klik = blok Markdown ditambah
    /// di akhir konten note.
    fn render_block_toolbar(
        &self,
        note_id: u64,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let snippets: [(&str, &str); 8] = [
            (s.block_bullet, "- Item baru\n"),
            (s.block_numbered, "1. Item baru\n"),
            (s.block_todo, "- [ ] Task baru\n"),
            (s.block_heading, "## Heading baru\n"),
            (s.block_quote, "> Kutipan\n"),
            (s.block_callout, "> [!note] Catatan penting\n"),
            (s.block_code, "```\ncode\n```\n"),
            (s.block_divider, "---\n"),
        ];

        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text_faint))
                    .child(s.block_label),
            );

        for (ix, (label, snippet)) in snippets.into_iter().enumerate() {
            bar = bar.child(
                Button::new(("insert-block", ix), &t, label)
                    .small()
                    .outline()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.state.append_block(note_id, snippet);
                    })),
            );
        }

        bar.child(
            Button::new("insert-image", &t, s.block_image)
                .primary()
                .small()
                .icon(IconName::Plus)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.upload_image(note_id, cx);
                })),
        )
    }

    /// Pilih gambar lewat dialog file bawaan platform GPUI, salin ke
    /// `<vault>/assets/`, lalu sisipkan sebagai blok gambar Markdown.
    fn upload_image(&self, note_id: u64, cx: &mut gpui::Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.state.strings().pick_image_prompt.into()),
        });
        let vault_root = self
            .state
            .vault
            .clone()
            .unwrap_or_else(crate::app::settings::default_vault_root);

        cx.spawn(async move |weak, cx| {
            let picked = rx
                .await
                .ok()
                .and_then(|result| result.ok())
                .flatten()
                .and_then(|mut paths| (!paths.is_empty()).then(|| paths.remove(0)));
            let Some(src) = picked else { return };
            let Some(dest) = save_image_to_vault(&src, &vault_root) else {
                return;
            };
            let alt = dest
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let md = format!("![{alt}]({})", dest.display());
            weak.update(cx, |this, _| {
                this.state.append_block(note_id, &md);
            })
            .ok();
        })
        .detach();
    }

    fn render_source_pane(&self, content: &str) -> impl IntoElement {
        let t = self.state.palette();
        let mut body = div()
            .id("source-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(self.state.modal_open(), |this| this.overflow_hidden())
            .p_4()
            .flex()
            .flex_col()
            .gap_1()
            .font_family("monospace")
            .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh));

        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim_start();
            let color = if trimmed.starts_with('#')
                || trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                rgb(t.accent)
            } else if trimmed.starts_with("```") || trimmed == "---" {
                rgb(t.text_faint)
            } else if trimmed.starts_with("- [")
                || trimmed.starts_with("![")
                || trimmed.starts_with('|')
            {
                rgb(t.text_muted)
            } else {
                rgb(t.text)
            };
            body = body.child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .w(px(26.0))
                            .flex_shrink_0()
                            .text_right()
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child((idx + 1).to_string()),
                    )
                    .child(div().flex_1().text_color(color).child(if line.is_empty() {
                        " ".to_string()
                    } else {
                        line.to_string()
                    })),
            );
        }

        pane(self.state.strings().source_label, body, t)
    }

    fn render_preview_pane(
        &self,
        content: &str,
        note_id: u64,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let mut body = div()
            .id("preview-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(self.state.modal_open(), |this| this.overflow_hidden())
            .p_5()
            .flex()
            .flex_col()
            .gap_3();

        for block in crate::features::vault::markdown::parse(content) {
            body = match block {
                Block::Heading { level, text } => {
                    let size = match level {
                        1 => div().text_size(px(t.font_title)).line_height(px(t.font_title_lh)),
                        2 => div().text_size(px(t.font_heading)).line_height(px(t.font_heading_lh)),
                        _ => div().text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh)),
                    };
                    body.child(
                        size.font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(t.text))
                            .when(t.rtl, |this| this.text_right())
                            .when(level == 1, |this| {
                                this.border_b_1().border_color(rgb(t.border)).pb_2()
                            })
                            .child(text),
                    )
                }
                Block::Paragraph(text) => body.child(
                    div()
                        .text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh))
                        .text_color(rgb(t.text))
                        .when(t.rtl, |this| this.text_right())
                        .child(text),
                ),
                Block::Task { done, text, line } => body.child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .child(
                            div().mt_1().child(
                                Checkbox::new(("task", line))
                                    .checked(done)
                                    .accessibility_label(s.toggle_task)
                                    .on_change(cx.listener(move |this, _checked, _, _| {
                                        this.state.toggle_task(note_id, line);
                                    })),
                            ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh))
                                .when(done, |this| {
                                    this.text_color(rgb(t.text_faint)).line_through()
                                })
                                .when(!done, |this| this.text_color(rgb(t.text)))
                                .child(text),
                        ),
                ),
                Block::Bullet { text, depth } => body.child(
                    div()
                        .flex()
                        .gap_2()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .when(!t.rtl, |this| this.pl(px(depth as f32 * 18.0)))
                        .when(t.rtl, |this| this.pr(px(depth as f32 * 18.0)))
                        .child(div().text_color(rgb(t.accent)).child("•"))
                        .child(div().flex_1().text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh)).text_color(rgb(t.text)).when(t.rtl, |this| this.text_right()).child(text)),
                ),
                Block::Ordered { text, number } => body.child(
                    div()
                        .flex()
                        .gap_2()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .child(
                            div()
                                .w(px(26.0))
                                .flex_shrink_0()
                                .text_color(rgb(t.accent))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(format!("{number}.")),
                        )
                        .child(div().flex_1().text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh)).text_color(rgb(t.text)).child(text)),
                ),
                Block::Divider => body.child(div().w_full().h(px(1.0)).bg(rgb(t.border))),
                Block::Callout(text) => body.child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .p_3()
                        .rounded_lg()
                        .bg(rgb(t.accent).opacity(0.10))
                        .border_1()
                        .border_color(rgb(t.accent).opacity(0.35))
                        .child(
                            div()
                                .w(px(20.0))
                                .h(px(20.0))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(t.accent))
                                .flex()
                                .items_center()
                                .justify_center()
                                .italic()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(t.on_accent))
                                .child("i"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh))
                                .text_color(rgb(t.text))
                                .when(t.rtl, |this| this.text_right())
                                .child(if text.is_empty() {
                                    s.callout_default.to_string()
                                } else {
                                    text
                                }),
                        ),
                ),
                Block::Image { alt, src } => {
                    let mut img_block = div().flex().flex_col().gap_1();
                    if Path::new(&src).exists() {
                        img_block = img_block.child(img(src.clone()).w(px(520.0)).rounded_lg());
                        if !alt.is_empty() {
                            img_block = img_block.child(
                                div()
                                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                    .text_color(rgb(t.text_faint))
                                    .child(alt),
                            );
                        }
                    } else {
                        img_block = img_block.child(
                            div()
                                .p_3()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(t.border))
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(s.image_not_found.replace("{src}", &src)),
                        );
                    }
                    body.child(img_block)
                }
                Block::Table { headers, rows } => {
                    let mut table = div()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(t.border))
                        .overflow_hidden()
                        .flex()
                        .flex_col();
                    let mut header_row = div()
                        .flex()
                        .when(t.rtl, |this| this.flex_row_reverse())
                        .bg(rgb(t.card_bg))
                        .border_b_1()
                        .border_color(rgb(t.border));
                    for header in &headers {
                        header_row = header_row.child(
                            div()
                                .flex_1()
                                .px_2()
                                .py_1()
                                .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(t.text_muted))
                                .when(t.rtl, |this| this.text_right())
                                .child(header.clone()),
                        );
                    }
                    table = table.child(header_row);
                    let last = rows.len().saturating_sub(1);
                    for (ri, row) in rows.iter().enumerate() {
                        let mut cells = div().flex().when(t.rtl, |this| this.flex_row_reverse());
                        if ri < last {
                            cells = cells.border_b_1().border_color(rgb(t.border));
                        }
                        for cell in row {
                            cells = cells.child(
                                div()
                                    .flex_1()
                                    .px_2()
                                    .py_1()
                                    .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                                    .text_color(rgb(t.text))
                                    .when(t.rtl, |this| this.text_right())
                                    .child(cell.clone()),
                            );
                        }
                        table = table.child(cells);
                    }
                    body.child(table)
                }
                Block::Code(code) => body.child(
                    div()
                        .p_3()
                        .rounded_lg()
                        .bg(rgb(t.code_bg))
                        .border_1()
                        .border_color(rgb(t.border))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .font_family("monospace")
                        .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                        .children(
                            code.lines()
                                .map(|l| div().text_color(rgb(t.text)).child(l.to_string()).into_any())
                                .collect::<Vec<_>>(),
                        ),
                ),
                Block::Quote(text) => body.child(
                    div()
                        .when(!t.rtl, |this| this.border_l_2().pl_3())
                        .when(t.rtl, |this| this.border_r_2().pr_3().text_right())
                        .border_color(rgb(t.accent))
                        .italic()
                        .text_size(px(t.font_body_l)).line_height(px(t.font_body_l_lh))
                        .text_color(rgb(t.text_muted))
                        .child(text),
                ),
            };
        }

        pane(self.state.strings().preview_label, body, t)
    }
}

/// Salin gambar terpilih ke `<vault>/assets/` (dedupe nama dengan sufiks -1, -2, …).
fn save_image_to_vault(src: &Path, vault_root: &Path) -> Option<PathBuf> {
    let dir = vault_root.join("assets");
    std::fs::create_dir_all(&dir).ok()?;

    let mut dest = dir.join(src.file_name()?);
    if dest.exists() {
        let stem = src.file_stem()?.to_string_lossy().into_owned();
        let ext = src
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();
        for n in 1.. {
            let candidate = if ext.is_empty() {
                dir.join(format!("{stem}-{n}"))
            } else {
                dir.join(format!("{stem}-{n}.{ext}"))
            };
            if !candidate.exists() {
                dest = candidate;
                break;
            }
        }
    }

    std::fs::copy(src, &dest).ok()?;
    Some(dest)
}

fn pane(label: &str, body: impl IntoElement, t: ThemePalette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .rounded_xl()
        .bg(rgb(t.panel_bg))
        .border_1()
        .border_color(rgb(t.border))
        .overflow_hidden()
        .child(
            div()
                .flex_shrink_0()
                .px_4()
                .py_2()
                .border_b_1()
                .border_color(rgb(t.border))
                .text_size(px(t.font_micro)).line_height(px(t.font_micro_lh))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(t.text_faint))
                .child(label.to_string()),
        )
        .child(body)
}

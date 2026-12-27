//! Parser Markdown ala Notion untuk preview. Pure & terpisah dari UI —
//! mendukung blok yang umum di notes developer: heading, paragraf,
//! task list, bullet bertingkat, numbered list, code fence, quote,
//! callout (`> [!note] ...`), divider, gambar, dan tabel GFM.
//! Renderer HTML penuh tidak diperlukan karena GPUI menggambar elemennya sendiri.

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    /// `line` = indeks baris di konten asli, untuk toggle checkbox.
    Task { done: bool, text: String, line: usize },
    /// `depth` dari indentasi (2 spasi per level), untuk bullet bersarang.
    Bullet { text: String, depth: usize },
    Ordered { text: String, number: String },
    Divider,
    Image { alt: String, src: String },
    Callout(String),
    Code(String),
    Quote(String),
    Table { headers: Vec<String>, rows: Vec<Vec<String>> },
}

fn clean_inline(text: &str) -> String {
    text.replace("**", "").replace('`', "")
}

fn indent_depth(raw: &str) -> usize {
    let spaces = raw.chars().take_while(|c| *c == ' ').count();
    (spaces / 2).min(3)
}

fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.contains('-') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn split_table_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| clean_inline(cell.trim()))
        .collect()
}

/// Pisah `![alt](src)` — None bila bukan baris gambar.
fn parse_image(trimmed: &str) -> Option<Block> {
    let rest = trimmed.strip_prefix("![")?;
    let (alt, rest) = rest.split_once("](")?;
    let src = rest.strip_suffix(')')?;
    Some(Block::Image {
        alt: alt.to_string(),
        src: src.trim().to_string(),
    })
}

/// Pisah prefix numbered list (`1. ` atau `1) `) — None bila bukan.
fn parse_ordered(trimmed: &str) -> Option<Block> {
    let digit_len = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    let number = &trimmed[..digit_len];
    let rest = &trimmed[digit_len..];
    let text = rest
        .strip_prefix(". ")
        .or_else(|| rest.strip_prefix(") "))?;
    Some(Block::Ordered {
        text: clean_inline(text),
        number: number.to_string(),
    })
}

pub fn parse(content: &str) -> Vec<Block> {
    let lines: Vec<&str> = content.lines().collect();
    let mut blocks = Vec::new();
    let mut code_lines: Vec<String> = Vec::new();
    let mut in_code = false;
    let mut i = 0;

    while i < lines.len() {
        let raw = lines[i];
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        let idx = i;
        i += 1;

        if trimmed.starts_with("```") {
            if in_code {
                blocks.push(Block::Code(code_lines.join("\n")));
                code_lines.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_lines.push(raw.to_string());
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }

        // Tabel GFM: baris header diikuti baris separator |---|.
        if trimmed.starts_with('|') && i < lines.len() && is_table_separator(lines[i]) {
            let headers = split_table_row(trimmed);
            i += 1; // lewati separator
            let mut rows = Vec::new();
            while i < lines.len() {
                let row = lines[i].trim_start();
                if !row.starts_with('|') || row.trim().is_empty() {
                    break;
                }
                rows.push(split_table_row(row));
                i += 1;
            }
            blocks.push(Block::Table { headers, rows });
            continue;
        }

        if let Some(image) = parse_image(trimmed) {
            blocks.push(image);
            continue;
        }
        if matches!(trimmed, "---" | "***" | "___") {
            blocks.push(Block::Divider);
            continue;
        }

        let heading_level = trimmed.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&heading_level) && trimmed[heading_level..].starts_with(' ') {
            blocks.push(Block::Heading {
                level: heading_level as u8,
                text: clean_inline(trimmed[heading_level..].trim()),
            });
        } else if let Some(task) = trimmed.strip_prefix("- [ ] ") {
            blocks.push(Block::Task { done: false, text: clean_inline(task), line: idx });
        } else if let Some(task) = trimmed.strip_prefix("- [x] ").or_else(|| trimmed.strip_prefix("- [X] ")) {
            blocks.push(Block::Task { done: true, text: clean_inline(task), line: idx });
        } else if let Some(bullet) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            blocks.push(Block::Bullet {
                text: clean_inline(bullet),
                depth: indent_depth(raw),
            });
        } else if let Some(ordered) = parse_ordered(trimmed) {
            blocks.push(ordered);
        } else if let Some(quote) = trimmed.strip_prefix("> ") {
            // Callout ala Notion/GitHub: > [!note] isi
            if let Some(rest) = quote.strip_prefix("[!") {
                if let Some((_, text)) = rest.split_once(']') {
                    let text = text.trim();
                    // Teks kosong dibiarkan kosong — label default callout
                    // ditentukan lokalisasi saat render.
                    blocks.push(Block::Callout(clean_inline(text)));
                    continue;
                }
            }
            blocks.push(Block::Quote(clean_inline(quote)));
        } else {
            blocks.push(Block::Paragraph(clean_inline(trimmed)));
        }
    }

    if in_code && !code_lines.is_empty() {
        blocks.push(Block::Code(code_lines.join("\n")));
    }
    blocks
}

/// Balik status task pada baris tertentu: `- [ ]` <-> `- [x]`.
pub fn toggle_task(content: &str, line_idx: usize) -> String {
    content
        .lines()
        .enumerate()
        .map(|(i, line)| {
            if i == line_idx {
                if line.contains("- [ ]") {
                    line.replacen("- [ ]", "- [x]", 1)
                } else if line.contains("- [x]") {
                    line.replacen("- [x]", "- [ ]", 1)
                } else if line.contains("- [X]") {
                    line.replacen("- [X]", "- [ ]", 1)
                } else {
                    line.to_string()
                }
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_blocks() {
        let md = "# Judul\n\nParagraf.\n\n- [x] selesai\n- [ ] belum\n\n- bullet\n\n```\ncode\n```";
        let blocks = parse(md);
        assert_eq!(blocks.len(), 6);
        assert_eq!(blocks[0], Block::Heading { level: 1, text: "Judul".into() });
        assert_eq!(blocks[2], Block::Task { done: true, text: "selesai".into(), line: 4 });
        assert_eq!(blocks[4], Block::Bullet { text: "bullet".into(), depth: 0 });
        assert_eq!(blocks[5], Block::Code("code".into()));
    }

    #[test]
    fn parses_notion_blocks() {
        let md = "- induk\n  - anak\n\n1. pertama\n2. kedua\n\n---\n\n![gambar](/tmp/a.png)\n\n> [!note] penting\n\n| A | B |\n|---|---|\n| 1 | 2 |";
        let blocks = parse(md);
        assert_eq!(blocks[0], Block::Bullet { text: "induk".into(), depth: 0 });
        assert_eq!(blocks[1], Block::Bullet { text: "anak".into(), depth: 1 });
        assert_eq!(blocks[2], Block::Ordered { text: "pertama".into(), number: "1".into() });
        assert_eq!(blocks[3], Block::Ordered { text: "kedua".into(), number: "2".into() });
        assert_eq!(blocks[4], Block::Divider);
        assert_eq!(
            blocks[5],
            Block::Image { alt: "gambar".into(), src: "/tmp/a.png".into() }
        );
        assert_eq!(blocks[6], Block::Callout("penting".into()));
        assert_eq!(
            blocks[7],
            Block::Table {
                headers: vec!["A".into(), "B".into()],
                rows: vec![vec!["1".into(), "2".into()]],
            }
        );
    }

    #[test]
    fn toggles_task_on_its_line() {
        let md = "# T\n- [ ] a\n- [x] b";
        assert_eq!(toggle_task(md, 1), "# T\n- [x] a\n- [x] b");
        assert_eq!(toggle_task(md, 2), "# T\n- [ ] a\n- [ ] b");
    }

    #[test]
    fn empty_and_blank_content_has_no_blocks() {
        assert!(parse("").is_empty());
        assert!(parse("\n\n   \n").is_empty());
    }

    #[test]
    fn unclosed_code_fence_still_yields_code_block() {
        let blocks = parse("```rust\nlet x = 1;");
        assert_eq!(blocks, vec![Block::Code("let x = 1;".into())]);
    }

    #[test]
    fn seven_hashes_is_not_a_heading() {
        let blocks = parse("####### bukan heading");
        assert_eq!(blocks.len(), 1);
        assert!(matches!(blocks[0], Block::Paragraph(_)));
    }

    #[test]
    fn malformed_image_is_a_paragraph() {
        let blocks = parse("![alt](tidak-ditutup");
        assert_eq!(blocks.len(), 1);
        assert!(matches!(blocks[0], Block::Paragraph(_)));
    }

    #[test]
    fn ordered_list_supports_parenthesis_style() {
        let blocks = parse("1) satu\n2) dua");
        assert_eq!(
            blocks[0],
            Block::Ordered { text: "satu".into(), number: "1".into() }
        );
        assert_eq!(
            blocks[1],
            Block::Ordered { text: "dua".into(), number: "2".into() }
        );
    }

    #[test]
    fn toggle_task_out_of_range_is_a_noop() {
        let md = "- [ ] a";
        assert_eq!(toggle_task(md, 99), md);
    }

    #[test]
    fn table_rows_stop_at_non_table_line() {
        let md = "| A |\n|---|\n| 1 |\nparagraf setelahnya";
        let blocks = parse(md);
        assert_eq!(blocks.len(), 2);
        assert!(matches!(blocks[0], Block::Table { .. }));
        assert_eq!(blocks[1], Block::Paragraph("paragraf setelahnya".into()));
    }
}

//! Parse/serialize frontmatter YAML di awal file `.md`.
//!
//! Kontrak (mengikuti konvensi Obsidian):
//! - File = `---\n<yaml>\n---\n<body>`; body disimpan apa adanya di `Note.content`.
//! - Key yang dikenal Tally: `title`, `status`, `priority`, `project`,
//!   `tags`, `due`. Nilai asing (mis. `created` milik user) dipertahankan
//!   di [`Frontmatter::extra`] dan ditulis ulang saat save — Tally tidak
//!   pernah menghapus data frontmatter yang bukan miliknya.
//! - Parsing longgar: file tanpa frontmatter, frontmatter rusak, atau
//!   nilai aneh (`status: In Progress`) tetap menghasilkan note yang
//!   terbaca, bukan error.
//!
//! Modul murni tanpa GPUI — di-unit-test langsung.

use serde_yaml::{Mapping, Value};

use super::note::{Priority, Status};

/// Satu blok frontmatter hasil parse (semua key opsional).
#[derive(Debug, Default, PartialEq)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub status: Option<Status>,
    pub priority: Option<Priority>,
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub due: Option<String>,
    /// Key yang tidak dikenal Tally — dipertahankan saat ditulis ulang.
    pub extra: Mapping,
}

/// Pisahkan frontmatter dari body. Mengembalikan `(None, content)` bila
/// tidak ada frontmatter valid di awal file (body utuh, tanpa data hilang).
pub fn split(content: &str) -> (Option<Frontmatter>, &str) {
    let Some((yaml, body)) = split_raw(content) else {
        return (None, content);
    };
    if yaml.trim().is_empty() {
        return (Some(Frontmatter::default()), body);
    }
    match serde_yaml::from_str::<Value>(&yaml) {
        Ok(Value::Mapping(map)) => (Some(from_mapping(map)), body),
        // Bukan mapping (mis. frontmatter berisi list) atau YAML rusak:
        // perlakukan seluruh file sebagai body biasa.
        _ => (None, content),
    }
}

/// Tulis frontmatter + body menjadi konten file utuh.
pub fn render(fm: &Frontmatter, body: &str) -> String {
    let mut map = Mapping::new();
    // Extra dulu, key known menimpanya — key Tally selalu menang.
    for (key, value) in &fm.extra {
        map.insert(key.clone(), value.clone());
    }
    let mut put = |key: &str, value: Value| {
        map.insert(Value::String(key.to_string()), value);
    };
    if let Some(title) = &fm.title {
        put("title", Value::String(title.clone()));
    }
    if let Some(status) = fm.status {
        put("status", Value::String(status_str(status).to_string()));
    }
    if let Some(priority) = fm.priority {
        put("priority", Value::String(priority_str(priority).to_string()));
    }
    if let Some(project) = &fm.project {
        put("project", Value::String(project.clone()));
    }
    if !fm.tags.is_empty() {
        put(
            "tags",
            Value::Sequence(fm.tags.iter().cloned().map(Value::String).collect()),
        );
    }
    if let Some(due) = &fm.due {
        put("due", Value::String(due.clone()));
    }
    let yaml = serde_yaml::to_string(&Value::Mapping(map)).unwrap_or_default();
    format!("---\n{yaml}---\n{body}")
}

/// String frontmatter untuk sebuah status (bentuk kebab-case, seragam
/// dengan yang dibaca [`parse_status`]).
pub fn status_str(status: Status) -> &'static str {
    match status {
        Status::Backlog => "backlog",
        Status::Todo => "todo",
        Status::InProgress => "in-progress",
        Status::Done => "done",
    }
}

/// String frontmatter untuk sebuah prioritas (bentuk lowercase).
pub fn priority_str(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Medium => "medium",
        Priority::High => "high",
    }
}

/// Baca status dari string frontmatter secara longgar: menerima
/// `in-progress`, `In Progress`, `in_progress`, `doing`, `completed`, dll.
/// `None` bila tidak dikenal (pemanggil memakai default).
pub fn parse_status(raw: &str) -> Option<Status> {
    let norm = raw.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    match norm.as_str() {
        "backlog" => Some(Status::Backlog),
        "todo" | "to-do" => Some(Status::Todo),
        "in-progress" | "inprogress" | "doing" => Some(Status::InProgress),
        "done" | "completed" => Some(Status::Done),
        _ => None,
    }
}

/// Baca prioritas dari string frontmatter secara longgar.
pub fn parse_priority(raw: &str) -> Option<Priority> {
    let norm = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        "low" | "renah" => Some(Priority::Low),
        "medium" | "med" | "normal" => Some(Priority::Medium),
        "high" => Some(Priority::High),
        _ => None,
    }
}

/// Cari pasangan fence `---` pertama. Mengembalukkan `(yaml, body)`.
fn split_raw(content: &str) -> Option<(&str, &str)> {
    let rest = content.strip_prefix("---")?;
    let rest = rest.strip_prefix('\n').or_else(|| rest.strip_prefix("\r\n"))?;
    let mut pos = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches('\n').trim_end_matches('\r');
        if trimmed == "---" {
            return Some((&rest[..pos], &rest[pos + line.len()..]));
        }
        pos += line.len();
    }
    // Fence pembuka tanpa penutup: bukan frontmatter.
    None
}

/// String representasi untuk nilai scalar (string apa adanya; angka/bool
/// diubah jadi teks). Bukan scalar → `None`.
fn scalar_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn from_mapping(mut map: Mapping) -> Frontmatter {    let mut fm = Frontmatter::default();
    let take_str = |map: &mut Mapping, key: &str| -> Option<String> {
        let value = map.remove(Value::String(key.to_string()))?;
        scalar_string(&value)
    };
    fm.title = take_str(&mut map, "title");
    if let Some(raw) = take_str(&mut map, "status") {
        fm.status = parse_status(&raw);
    }
    if let Some(raw) = take_str(&mut map, "priority") {
        fm.priority = parse_priority(&raw);
    }
    fm.project = take_str(&mut map, "project");
    fm.due = take_str(&mut map, "due");
    if let Some(value) = map.remove(Value::String("tags".to_string())) {
        fm.tags = match value {
            // `tags: bug` (string tunggal) diperlakukan daftar koma.
            Value::String(s) => s
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect(),
            Value::Sequence(items) => items
                .into_iter()
                .filter_map(|item| scalar_string(&item))
                .collect(),
            _ => Vec::new(),
        };
    }
    // Sisa key dipertahankan apa adanya.
    fm.extra = map;
    fm
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_fm() -> Frontmatter {
        Frontmatter {
            title: Some("Fix: window tidak terbuka".to_string()),
            status: Some(Status::InProgress),
            priority: Some(Priority::High),
            project: Some("tally".to_string()),
            tags: vec!["bug".to_string(), "ui".to_string()],
            due: Some("30 Dec".to_string()),
            extra: Mapping::new(),
        }
    }

    #[test]
    fn render_then_split_roundtrips_every_field() {
        let fm = sample_fm();
        let body = "# Judul\n\nIsi catatan.\n\n- [ ] langkah\n";
        let file = render(&fm, body);
        let (parsed, parsed_body) = split(&file);
        let parsed = parsed.expect("frontmatter harus terbaca");
        assert_eq!(parsed, fm);
        assert_eq!(parsed_body, body);
    }

    #[test]
    fn file_without_frontmatter_keeps_whole_content_as_body() {
        let content = "# Hanya body\n\ntanpa frontmatter.\n";
        let (fm, body) = split(content);
        assert!(fm.is_none());
        assert_eq!(body, content);
    }

    #[test]
    fn unclosed_fence_is_not_treated_as_frontmatter() {
        let content = "---\ntitle: hilang penutup\n\nbody juga hilang\n";
        let (fm, body) = split(content);
        assert!(fm.is_none(), "fence tanpa penutup harus ditolak");
        assert_eq!(body, content, "tidak boleh ada data yang hilang");
    }

    #[test]
    fn broken_yaml_falls_back_to_body() {
        let content = "---\ntitle: [rusak\n---\nbody\n";
        let (fm, body) = split(content);
        assert!(fm.is_none());
        assert_eq!(body, content);
    }

    #[test]
    fn unknown_keys_survive_a_rewrite() {
        let content = "---\ntitle: Note\ncssclass: wide\ncreated: 2026-01-01\n---\nbody\n";
        let (fm, _) = split(content);
        let fm = fm.expect("harus terbaca");
        assert_eq!(fm.title.as_deref(), Some("Note"));
        assert!(fm.extra.contains_key(Value::String("created".into())));
        let rewritten = render(&fm, "body\n");
        assert!(rewritten.contains("cssclass: wide"));
        assert!(rewritten.contains("created: 2026-01-01"));
        assert!(rewritten.contains("title: Note"));
    }

    #[test]
    fn status_and_priority_parse_leniently() {
        assert_eq!(parse_status("In Progress"), Some(Status::InProgress));
        assert_eq!(parse_status("in_progress"), Some(Status::InProgress));
        assert_eq!(parse_status("Doing"), Some(Status::InProgress));
        assert_eq!(parse_status("completed"), Some(Status::Done));
        assert_eq!(parse_status("bogus"), None);
        assert_eq!(parse_priority("Medium"), Some(Priority::Medium));
        assert_eq!(parse_priority("high "), Some(Priority::High));
        assert_eq!(parse_priority("urgent"), None);
    }

    #[test]
    fn tags_accept_flow_list_and_single_string() {
        let flow = "---\ntags: [a, b]\n---\nx\n";
        let (fm, _) = split(flow);
        let fm = fm.expect("terbaca");
        assert_eq!(fm.tags, vec!["a", "b"]);

        let single = "---\ntags: bug, ui\n---\nx\n";
        let (fm, _) = split(single);
        let fm = fm.expect("terbaca");
        assert_eq!(fm.tags, vec!["bug", "ui"]);
    }

    #[test]
    fn empty_frontmatter_fence_yields_default() {
        let (fm, body) = split("---\n---\nbody\n");
        let fm = fm.expect("terbaca");
        assert_eq!(fm, Frontmatter::default());
        assert_eq!(body, "body\n");
    }

    #[test]
    fn numeric_and_bool_values_do_not_break_parsing() {
        let content = "---\ntitle: 42\ndue: 30\npriority: true\n---\nx\n";
        let (fm, _) = split(content);
        let fm = fm.expect("terbaca");
        assert_eq!(fm.title.as_deref(), Some("42"));
        assert_eq!(fm.due.as_deref(), Some("30"));
        // `priority: true` bukan prioritas yang dikenal → None, bukan error.
        assert_eq!(fm.priority, None);
    }
}

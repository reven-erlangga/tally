//! Storage vault: baca/tulis catatan sebagai file `.md` + frontmatter YAML.
//!
//! Layout vault (mengikuti pola Obsidian — folder biasa, file biasa):
//!
//! ```text
//! <vault>/
//! ├── judul-catatan.md     ← satu note = satu file, frontmatter + body
//! ├── .tally/
//! │   └── projects.json    ← registry project (nama, warna, ikon)
//! └── assets/              ← gambar yang disisipkan editor
//! ```
//!
//! Aturan:
//! - Frontmatter adalah sumber kebenaran untuk `title/status/priority/
//!   project/tags/due`; body = `Note.content` tanpa fence.
//! - `updated` tidak disimpan — dihitung dari mtime file saat load,
//!   sehingga label "2h ago" selalu benar setelah restart.
//! - `id` tidak disimpan — diurutkan dari path saat load; cukup untuk
//!   seleksi/drag dalam sesi.
//! - File yang bukan `.md` atau rusak dibuang dari hasil load (dicatat
//!   ke stderr), tidak menggagalkan seluruh vault.
//!
//! Modul murni tanpa GPUI — di-unit-test dengan folder sementara.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::frontmatter::{self, Frontmatter};
use super::note::{Note, Priority, Project, Status};

/// Penanda file `.tally/` di dalam vault.
const TALLY_DIR: &str = ".tally";
/// Registry project (warna + ikon pilihan user) di dalam `.tally/`.
const PROJECTS_FILE: &str = "projects.json";

/// Buka (atau buat) vault di `root`, lalu load semua note `.md`.
///
/// Urutan path di-sort agar `id` stabil antar-launch. Vault baru yang
/// belum berisi catatan diisi seed supaya aplikasi tidak pernah kosong
/// saat pertama kali jalan.
pub fn load(root: &Path) -> io::Result<(Vec<Note>, Vec<Project>)> {
    std::fs::create_dir_all(root)?;
    let mut paths = Vec::new();
    collect_md_files(root, root, &mut paths)?;
    paths.sort();

    let mut notes = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        match read_note(path, root, index as u64 + 1) {
            Ok(Some(note)) => notes.push(note),
            Ok(None) => {}
            Err(error) => eprintln!("tally: skip {}: {error}", path.display()),
        }
    }

    let mut projects = load_projects(root);
    // Project yang dirujuk note tapi belum terdaftar tetap ikut (warna
    // diturunkan dari nama, ikon default) — sama seperti load lama.
    for note in &notes {
        if !projects.iter().any(|p| p.name == note.project) {
            projects.push(Project {
                name: note.project.clone(),
                color_index: crate::shared::theme::ThemePalette::project_color_index_for_name(
                    &note.project,
                ),
                icon_index: crate::shared::project_icons::DEFAULT_ICON_INDEX,
            });
        }
    }
    projects.sort_by(|a, b| a.name.cmp(&b.name));

    Ok((notes, projects))
}

/// Tulis satu note ke filenya di dalam vault. Note baru (`file` kosong)
/// mendapatkan nama file dari judul, dengan dedupe `judul-1.md`, `judul-2.md`.
pub fn save_note(root: &Path, note: &mut Note) -> io::Result<PathBuf> {
    let path = if note.file.is_empty() {
        let path = unique_path(root, &note.title);
        note.file = relative(root, &path)?;
        path
    } else {
        root.join(&note.file)
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = frontmatter::render(&frontmatter_of(note), &note.content);
    std::fs::write(&path, content)?;
    Ok(path)
}

/// Simpan registry project (nama, warna, ikon) ke `.tally/projects.json`.
pub fn save_projects(root: &Path, projects: &[Project]) -> io::Result<()> {
    let dir = root.join(TALLY_DIR);
    std::fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(projects)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    std::fs::write(dir.join(PROJECTS_FILE), json)
}

/// Baca registry project; korup/hilang = daftar kosong (bukan fatal).
pub fn load_projects(root: &Path) -> Vec<Project> {
    std::fs::read_to_string(root.join(TALLY_DIR).join(PROJECTS_FILE))
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Label waktu relatif dari mtime file, format sama dengan label activity
/// ("now", "5m ago", "2h ago", "3d ago", "1w ago") agar bisa di-parse
/// `activity_time` dan `Activity::recency_rank`.
pub fn updated_label(mtime: SystemTime) -> String {
    let age = SystemTime::now()
        .duration_since(mtime)
        .unwrap_or(Duration::ZERO);
    let secs = age.as_secs();
    if secs < 60 {
        "now".to_string()
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86_400 {
        format!("{}h ago", secs / 3600)
    } else if secs < 604_800 {
        format!("{}d ago", secs / 86_400)
    } else {
        format!("{}w ago", secs / 604_800)
    }
}

/// Path relatif note terhadap root (dipakai `Note.file`, untuk save ulang
/// dan untuk tampilan). Path sudah pasti di dalam root karena diambil dari
/// hasil walk root.
fn relative(root: &Path, path: &Path) -> io::Result<String> {
    path.strip_prefix(root)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "di luar vault"))
}

/// Baca satu file `.md` menjadi `Note`. `Ok(None)` = file kosong/tanpa
/// judul yang bisa dipakai (tidak dihitung sebagai note).
fn read_note(path: &Path, root: &Path, id: u64) -> io::Result<Option<Note>> {
    let raw = std::fs::read(path)?;
    let content = String::from_utf8_lossy(&raw).into_owned();
    let (fm, body) = frontmatter::split(&content);

    let file_stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let title = fm
        .as_ref()
        .and_then(|f| f.title.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(file_stem);
    if title.trim().is_empty() {
        return Ok(None);
    }

    let mtime = std::fs::metadata(path)?.modified().ok();
    let updated = mtime.map(updated_label).unwrap_or_else(|| "now".into());

    let note = match fm {
        Some(fm) => Note {
            id,
            title,
            content: body.to_string(),
            status: fm.status.unwrap_or(Status::Backlog),
            priority: fm.priority.unwrap_or(Priority::Medium),
            project: fm.project.unwrap_or_else(|| "inbox".to_string()),
            tags: fm.tags,
            due: fm.due,
            updated,
            file: relative(root, path)?,
            extra: fm.extra,
        },
        // Tanpa frontmatter: file biasa tetap tampil sebagai note.
        None => Note {
            id,
            title,
            content: body.to_string(),
            status: Status::Backlog,
            priority: Priority::Medium,
            project: "inbox".to_string(),
            tags: Vec::new(),
            due: None,
            updated,
            file: relative(root, path)?,
            extra: Default::default(),
        },
    };
    Ok(Some(note))
}

/// Susun frontmatter dari isi note (sumber: field note + extra tersimpan).
fn frontmatter_of(note: &Note) -> Frontmatter {
    Frontmatter {
        title: Some(note.title.clone()),
        status: Some(note.status),
        priority: Some(note.priority),
        project: Some(note.project.clone()),
        tags: note.tags.clone(),
        due: note.due.clone(),
        extra: note.extra.clone(),
    }
}

/// Kumpulkan semua file `.md` di bawah `dir` (rekursif, lewati dot-dir
/// seperti `.tally` dan `.obsidian` agar file internal tidak ikut jadi note).
fn collect_md_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_md_files(root, &path, out)?;
        } else if file_type.is_file() && path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Buat path unik untuk judul baru: `Judul.md`, lalu `Judul-1.md`, dst.
fn unique_path(root: &Path, title: &str) -> PathBuf {
    let stem = sanitize_filename(title);
    let mut path = root.join(format!("{stem}.md"));
    let mut counter = 1;
    while path.exists() {
        path = root.join(format!("{stem}-{counter}.md"));
        counter += 1;
    }
    path
}

/// Bersihkan judul menjadi nama file yang aman di Linux/macOS/Windows:
/// buang karakter terlarang, titik/spasi di ujung, dan batasi panjang.
fn sanitize_filename(title: &str) -> String {
    let mut name: String = title
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    while name.starts_with('.') || name.starts_with(' ') {
        name.remove(0);
    }
    while name.ends_with('.') || name.ends_with(' ') {
        name.pop();
    }
    // Batasi 100 char (nama file aman untuk semua filesystem).
    if name.chars().count() > 100 {
        name = name.chars().take(100).collect();
        while name.ends_with('.') || name.ends_with(' ') || name.ends_with('-') {
            name.pop();
        }
    }
    if name.is_empty() {
        "untitled".to_string()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::vault::note::{Priority, Status};

    fn temp_vault() -> tempfile::TempDir {
        tempfile::tempdir().expect("vault sementara")
    }

    fn sample_note() -> Note {
        Note {
            id: 1,
            title: "Fix: window Wayland".to_string(),
            content: "# Judul\n\nIsi.\n\n- [ ] langkah\n".to_string(),
            status: Status::Todo,
            priority: Priority::High,
            project: "tally".to_string(),
            tags: vec!["bug".to_string()],
            due: Some("28 Dec".to_string()),
            updated: "now".to_string(),
            file: String::new(),
            extra: Default::default(),
        }
    }

    #[test]
    fn save_then_load_roundtrips_a_note() {
        let dir = temp_vault();
        let root = dir.path();
        let mut note = sample_note();
        save_note(root, &mut note).expect("save");
        assert!(!note.file.is_empty(), "file harus terisi saat save pertama");
        assert!(root.join(&note.file).exists(), "file harus ada di vault");

        let (notes, _) = load(root).expect("load");
        assert_eq!(notes.len(), 1);
        let loaded = &notes[0];
        assert_eq!(loaded.title, note.title);
        assert_eq!(loaded.content, note.content);
        assert_eq!(loaded.status, note.status);
        assert_eq!(loaded.priority, note.priority);
        assert_eq!(loaded.project, note.project);
        assert_eq!(loaded.tags, note.tags);
        assert_eq!(loaded.due, note.due);
        assert_eq!(loaded.file, note.file);
    }

    #[test]
    fn save_keeps_the_same_path_on_rewrite() {
        let dir = temp_vault();
        let root = dir.path();
        let mut note = sample_note();
        save_note(root, &mut note).expect("save 1");
        let first = note.file.clone();

        note.status = Status::Done;
        save_note(root, &mut note).expect("save 2");
        assert_eq!(note.file, first, "rewrite tidak boleh ganti nama file");

        let (notes, _) = load(root).expect("load");
        assert_eq!(notes.len(), 1, "tidak boleh ada duplikat");
        assert_eq!(notes[0].status, Status::Done, "status harus ikut tersimpan");
    }

    #[test]
    fn new_notes_with_the_same_title_get_unique_files() {
        let dir = temp_vault();
        let root = dir.path();
        let mut a = sample_note();
        let mut b = sample_note();
        save_note(root, &mut a).expect("save a");
        save_note(root, &mut b).expect("save b");
        assert_ne!(a.file, b.file, "judul sama harus dapat file berbeda");
        assert!(root.join(&a.file).exists());
        assert!(root.join(&b.file).exists());
    }

    #[test]
    fn illegal_title_characters_are_sanitized() {
        let dir = temp_vault();
        let root = dir.path();
        let mut note = sample_note();
        note.title = "a/b\\c:d*e?g<h>i|j".to_string();
        save_note(root, &mut note).expect("save");
        assert!(
            !note.file.contains(['/', '\\', ':', '*', '?', '<', '>', '|']),
            "nama file bersih: {}",
            note.file
        );
        assert!(root.join(&note.file).exists());
    }

    #[test]
    fn dot_directories_and_non_md_files_are_ignored() {
        let dir = temp_vault();
        let root = dir.path();
        std::fs::create_dir_all(root.join(".tally")).unwrap();
        std::fs::write(root.join(".tally").join("projects.json"), "[]").unwrap();
        std::fs::create_dir_all(root.join("assets")).unwrap();
        std::fs::write(root.join("assets").join("gambar.png"), "x").unwrap();
        std::fs::write(root.join("catatan.md"), "---\ntitle: A\n---\nbody\n").unwrap();
        std::fs::write(root.join("bukan-note.txt"), "biasa").unwrap();

        let (notes, _) = load(root).expect("load");
        assert_eq!(notes.len(), 1, "hanya .md non-hidden yang jadi note");
        assert_eq!(notes[0].title, "A");
    }

    #[test]
    fn broken_files_do_not_break_the_whole_vault() {
        let dir = temp_vault();
        let root = dir.path();
        std::fs::write(root.join("baik.md"), "---\ntitle: Baik\n---\nisi\n").unwrap();
        std::fs::write(root.join("rusak.md"), "---\ntitle: [rusak\n---\nisi\n").unwrap();

        let (notes, _) = load(root).expect("load tidak boleh gagal total");
        // File rusak tetap terbaca sebagai body-only (tanpa frontmatter).
        assert_eq!(notes.len(), 2);
        assert!(notes.iter().any(|n| n.title == "Baik"));
        assert!(notes.iter().any(|n| n.title == "rusak"));
    }

    #[test]
    fn file_without_frontmatter_loads_with_defaults() {
        let dir = temp_vault();
        let root = dir.path();
        std::fs::write(root.join("catatan.md"), "# Hanya body\n").unwrap();

        let (notes, _) = load(root).expect("load");
        assert_eq!(notes.len(), 1);
        let note = &notes[0];
        assert_eq!(note.title, "catatan", "judul dari nama file");
        assert_eq!(note.status, Status::Backlog);
        assert_eq!(note.project, "inbox");
        assert_eq!(note.content, "# Hanya body\n");
    }

    #[test]
    fn updated_label_comes_from_mtime() {
        let dir = temp_vault();
        let root = dir.path();
        let mut note = sample_note();
        save_note(root, &mut note).expect("save");

        let (notes, _) = load(root).expect("load");
        // File baru saja ditulis → "now" (bukan label seed basi "2h ago").
        assert_eq!(notes[0].updated, "now");
    }

    #[test]
    fn relative_time_labels_follow_the_activity_format() {
        let now = SystemTime::now();
        assert_eq!(updated_label(now), "now");
        assert_eq!(
            updated_label(now - Duration::from_secs(120)),
            "2m ago"
        );
        assert_eq!(
            updated_label(now - Duration::from_secs(2 * 3600)),
            "2h ago"
        );
        assert_eq!(
            updated_label(now - Duration::from_secs(3 * 86_400)),
            "3d ago"
        );
        assert_eq!(
            updated_label(now - Duration::from_secs(14 * 86_400)),
            "2w ago"
        );
    }

    #[test]
    fn projects_registry_roundtrips() {
        let dir = temp_vault();
        let root = dir.path();
        let projects = vec![
            Project { name: "tally".into(), color_index: 2, icon_index: 3 },
            Project { name: "web".into(), color_index: 5, icon_index: 0 },
        ];
        save_projects(root, &projects).expect("save projects");
        let loaded = load_projects(root);
        assert_eq!(loaded, projects);
    }

    #[test]
    fn missing_or_corrupt_projects_registry_is_empty_not_fatal() {
        let dir = temp_vault();
        let root = dir.path();
        assert!(load_projects(root).is_empty());
        std::fs::create_dir_all(root.join(TALLY_DIR)).unwrap();
        std::fs::write(root.join(TALLY_DIR).join(PROJECTS_FILE), "{corrupt").unwrap();
        assert!(load_projects(root).is_empty());
    }

    #[test]
    fn load_registers_projects_referenced_by_notes() {
        let dir = temp_vault();
        let root = dir.path();
        let mut note = sample_note();
        note.project = "belum-terdaftar".into();
        save_note(root, &mut note).expect("save");

        let (notes, projects) = load(root).expect("load");
        assert_eq!(notes.len(), 1);
        assert!(
            projects.iter().any(|p| p.name == "belum-terdaftar"),
            "project note harus muncul di registry: {projects:?}"
        );
    }

    #[test]
    fn sanitize_filename_cases() {
        assert_eq!(sanitize_filename("  judul  "), "judul");
        assert_eq!(sanitize_filename("..."), "untitled");
        assert_eq!(sanitize_filename(""), "untitled");
        assert_eq!(sanitize_filename("a:b"), "a-b");
        assert_eq!(sanitize_filename(".hidden"), "hidden");
        let long = "x".repeat(150);
        assert!(sanitize_filename(&long).chars().count() <= 100);
    }

    #[test]
    fn empty_vault_loads_without_error() {
        let dir = temp_vault();
        let (notes, projects) = load(dir.path()).expect("vault kosong valid");
        assert!(notes.is_empty());
        assert!(projects.is_empty());
    }
}

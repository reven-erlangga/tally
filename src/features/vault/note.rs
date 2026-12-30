//! Model domain murni (tanpa dependensi GPUI).
//!
//! Satu `Note` = satu kartu Kanban = satu file `.md` di vault;
//! `status`/`priority`/`project`/`tags` dipersist sebagai YAML frontmatter
//! oleh `storage` tanpa mengubah views.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Backlog,
    Todo,
    InProgress,
    Done,
}

impl Status {
    pub const ALL: [Status; 4] = [Status::Backlog, Status::Todo, Status::InProgress, Status::Done];

    /// Indeks kolom kanban (0–3) mengikuti urutan `ALL`.
    pub fn idx(self) -> usize {
        match self {
            Status::Backlog => 0,
            Status::Todo => 1,
            Status::InProgress => 2,
            Status::Done => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
}

/// Project/group pemilik kartu. Terdaftar eksplisit di state agar
/// project kosong (belum ada kartu) tetap ada dan punya warna pilihan.
/// Dipersist ke `<vault>/.tally/projects.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    /// Indeks ke palet warna project (0–5, lihat `theme::ThemePalette`).
    #[serde(default)]
    pub color_index: usize,
    /// Indeks ke katalog ikon project (`shared::project_icons::PROJECT_ICONS`).
    #[serde(default)]
    pub icon_index: usize,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub id: u64,
    pub title: String,
    /// Isi Markdown (body, tanpa frontmatter).
    pub content: String,
    pub status: Status,
    pub priority: Priority,
    /// Group/project pemilik kartu.
    pub project: String,
    pub tags: Vec<String>,
    /// Label tanggal tampil, mis. "30 Dec" — nanti diganti tanggal asli.
    pub due: Option<String>,
    /// Label waktu relatif, mis. "2h ago" — dihitung dari mtime file
    /// saat load, bukan disimpan di frontmatter.
    pub updated: String,
    /// Path relatif file note di dalam vault (kosong untuk note baru
    /// yang belum pernah disimpan; diisi `storage::save_note`).
    pub file: String,
    /// Key frontmatter asing (bukan milik Tally) — dipertahankan agar
    /// rewrite tidak menghapus data file milik aplikasi lain.
    pub extra: serde_yaml::Mapping,
}

impl Note {
    /// (selesai, total) dari task list `- [ ]` di konten.
    pub fn task_progress(&self) -> (usize, usize) {
        let mut done = 0;
        let mut total = 0;
        for line in self.content.lines() {
            let line = line.trim_start();
            if line.starts_with("- [ ]") {
                total += 1;
            } else if line.starts_with("- [x]") || line.starts_with("- [X]") {
                total += 1;
                done += 1;
            }
        }
        (done, total)
    }

    /// Baris teks biasa pertama untuk cuplikan di kartu.
    pub fn excerpt(&self) -> String {
        for line in self.content.lines() {
            let line = line.trim();
            if line.is_empty()
                || line.starts_with('#')
                || line.starts_with('-')
                || line.starts_with('>')
                || line.starts_with("```")
            {
                continue;
            }
            let clean: String = line.chars().filter(|c| *c != '`').collect();
            if clean.chars().count() > 96 {
                return format!("{}…", clean.chars().take(96).collect::<String>());
            }
            return clean;
        }
        String::new()
    }
}

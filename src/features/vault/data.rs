//! Seed data dummy untuk UI v1. Nanti diganti pembacaan vault `.md` dari disk.

use crate::features::vault::activity::{Activity, ActivityKind};
use crate::features::vault::note::{Note, Priority, Status};

fn note(
    id: u64,
    title: &str,
    project: &str,
    status: Status,
    priority: Priority,
    tags: &[&str],
    due: Option<&str>,
    updated: &str,
    content: &str,
) -> Note {
    Note {
        id,
        title: title.to_string(),
        content: content.to_string(),
        status,
        priority,
        project: project.to_string(),
        tags: tags.iter().map(|t| t.to_string()).collect(),
        due: due.map(str::to_string),
        updated: updated.to_string(),
        file: String::new(),
        extra: Default::default(),
    }
}

pub fn seed_notes() -> Vec<Note> {
    vec![
        note(
            1,
            "Bangun UI Tally: board + editor split",
            "tally",
            Status::InProgress,
            Priority::High,
            &["feature", "ui"],
            Some("30 Dec"),
            "2h ago",
            "# UI v1 checklist\n\nShell GPUI dengan data dummy dulu, storage menyusul.\n\n- [x] Layout header + sidebar\n- [x] Board Kanban ter-group per project\n- [ ] Drag kartu antar kolom\n- [ ] Pane editor source + preview\n\n> Keputusan: kartu dikelompokkan per project di dalam tiap kolom status.",
        ),
        note(
            2,
            "Fix: window tidak terbuka di Wayland sesi kedua",
            "tally",
            Status::Todo,
            Priority::High,
            &["bug"],
            Some("28 Dec"),
            "5h ago",
            "Setelah restart sesi, `application()` kadang gagal memilih backend.\n\n- [ ] Reproduksi di sesi Wayland bersih\n- [ ] Cek urutan inisialisasi `gpui_platform`",
        ),
        note(
            3,
            "Riset pemetaan frontmatter ke kolom board",
            "tally",
            Status::Backlog,
            Priority::Medium,
            &["research"],
            None,
            "1d ago",
            "Kolom board diturunkan dari field `status` di frontmatter tiap file.\n\nPertanyaan terbuka soal nama kolom kustom per vault.",
        ),
        note(
            4,
            "Setup ulang dotfiles untuk mesin baru",
            "dotfiles",
            Status::Done,
            Priority::Medium,
            &["infra"],
            None,
            "3d ago",
            "Pakai chezmoi, pisahkan config per OS.\n\n- [x] zsh + starship\n- [x] nvim\n- [x] git config",
        ),
        note(
            5,
            "Migrasi server: pindah ke Debian 13",
            "infra-notes",
            Status::InProgress,
            Priority::High,
            &["infra", "server"],
            Some("02 Jan"),
            "8h ago",
            "Checklist migrasi produksi.\n\n- [x] Snapshot sebelum migrasi\n- [ ] Deploy ulang service utama\n- [ ] Verifikasi SSL renewal\n\n```bash\napt update && apt full-upgrade\n```",
        ),
        note(
            6,
            "Draft: struktur vault multi-project",
            "infra-notes",
            Status::Todo,
            Priority::Low,
            &["docs", "vault"],
            None,
            "4d ago",
            "Usulan: satu vault, project = folder. Assets per project di folder `assets/<project>/`.",
        ),
        note(
            7,
            "Catatan rapat: scope MVP vs v2",
            "client-portal",
            Status::Done,
            Priority::Medium,
            &["docs", "meeting"],
            None,
            "1w ago",
            "MVP: board + editor markdown + search.\n\nDitolak untuk v1: sinkronisasi cloud dan kolaborasi real-time.",
        ),
        note(
            8,
            "Perbaiki styling kartu saat teks panjang",
            "client-portal",
            Status::Backlog,
            Priority::Low,
            &["bug", "ui"],
            None,
            "6d ago",
            "Judul sangat panjang membuat tinggi kartu tidak konsisten antar kolom.\n\nBatasi 2 baris + ellipsis.",
        ),
        note(
            9,
            "Eksperimen: syntax highlight code block",
            "tally",
            Status::Backlog,
            Priority::Low,
            &["research", "ui"],
            None,
            "2d ago",
            "Opsi: `syntect` (gampang) vs tree-sitter (konsisten dengan editor aslinya).\n\nMulai dari syntect untuk preview.",
        ),
        note(
            10,
            "Tulis README vault contoh untuk onboarding",
            "dotfiles",
            Status::Todo,
            Priority::Medium,
            &["docs"],
            Some("05 Jan"),
            "1d ago",
            "# Onboarding\n\nVault contoh berisi 3 project dummy agar user langsung melihat board ter-group.\n\n## Langkah\n\n1. Pilih folder vault\n2. Board langsung terisi dari file .md\n  - status dari frontmatter\n  - group dari nama project\n\n---\n\n> [!note] Semua blok ini dirender preview, bukan teks polos.\n\n| Blok | Dukungan |\n|---|---|\n| Bullet + numbered | Ya |\n| Tabel | Ya |\n| Gambar | Ya |\n\n- [ ] Sertakan file `board.toml` contoh",
        ),
    ]
}

/// Riwayat aktivitas awal diturunkan dari seed notes: catatan selesai
/// menjadi "menyelesaikan", yang sedang berjalan menjadi "memindahkan ke
/// Sedang Berlangsung", sisanya "membuat". Diurutkan dari yang terbaru.
pub fn seed_activities(notes: &[Note]) -> Vec<Activity> {
    let mut activities: Vec<Activity> = notes
        .iter()
        .map(|note| {
            let (kind, from, to) = match note.status {
                Status::Done => (ActivityKind::Completed, None, Some(Status::Done)),
                Status::InProgress => (
                    ActivityKind::Moved,
                    Some(Status::Todo),
                    Some(Status::InProgress),
                ),
                status => (ActivityKind::Created, None, Some(status)),
            };
            Activity {
                kind,
                note: note.title.clone(),
                project: note.project.clone(),
                from,
                to,
                at: note.updated.clone(),
            }
        })
        .collect();
    activities.sort_by_key(|a| Activity::recency_rank(&a.at));
    activities.truncate(12);
    activities
}

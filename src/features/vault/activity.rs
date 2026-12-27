//! Riwayat aktivitas untuk dashboard: aksi nyata user (membuat catatan,
//! memindahkan kartu, menyelesaikan tugas, membuat proyek) dicatat di
//! `AppState` dan ditampilkan di halaman Dashboard.
//!
//! Semua teks aktivitas dibentuk saat render lewat template i18n agar
//! mengikuti bahasa aktif; model di sini hanya menyimpan data terstruktur.

use super::note::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Created,
    Moved,
    Completed,
    ProjectCreated,
    TaskDone,
    TaskReopened,
    Edited,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    pub kind: ActivityKind,
    /// Judul catatan saat aksi terjadi (kosong untuk aksi level proyek).
    pub note: String,
    /// Proyek terkait (untuk filter & warna baris aktivitas).
    pub project: String,
    pub from: Option<Status>,
    pub to: Option<Status>,
    /// Label waktu relatif, mis. "2h ago" atau "now".
    pub at: String,
}

impl Activity {
    /// Urutan prioritas umur label relatif: makin kecil makin baru.
    /// Menerima label ringkas seperti "now", "5h ago", "2d ago", "1w ago".
    /// Dipakai untuk mengurutkan seed activity agar mirip linimasa nyata.
    pub fn recency_rank(at: &str) -> u64 {
        let at = at.trim();
        if at == "now" {
            return 0;
        }
        let split = at.find(|c: char| !c.is_ascii_digit()).unwrap_or(at.len());
        let number: u64 = at[..split].parse().unwrap_or(u64::MAX / 4);
        let unit = at[split..].chars().next().unwrap_or('h');
        let multiplier = match unit {
            'm' => 1,
            'h' => 60,
            'd' => 60 * 24,
            'w' => 60 * 24 * 7,
            _ => 60,
        };
        number.saturating_mul(multiplier)
    }

}

#[cfg(test)]
mod tests {
    use super::Activity;

    #[test]
    fn recency_rank_orders_relative_labels() {
        let mut labels = ["1w ago", "5h ago", "now", "2d ago", "1d ago"];
        labels.sort_by_key(|l| Activity::recency_rank(l));
        assert_eq!(labels, ["now", "5h ago", "1d ago", "2d ago", "1w ago"]);
        assert!(Activity::recency_rank("garbage") > Activity::recency_rank("1w ago"));
    }
}

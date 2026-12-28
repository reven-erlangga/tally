//! Organism: gabungan atom + molekul yang membentuk satu bagian UI utuh.
//!
//! Satu berkas per komponen. Organism di sini harus generik dan tidak tahu
//! state fitur; bagian UI yang butuh `AppState` (header, sidebar, board)
//! tetap tinggal di `features/` sebagai view masing-masing.
//!
//! Saat ini:
//! - [`ModalBackdrop`] — latar gelap modal, penempatan panel, animasi
//!   buka/tutup, dan klik-luar-untuk-menutup. Dipakai modal proyek dan
//!   palette pencarian.

mod modal_backdrop;

pub use modal_backdrop::ModalBackdrop;

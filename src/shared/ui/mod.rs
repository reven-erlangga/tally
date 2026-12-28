//! Sistem UI bersama, disusun dengan pendekatan atomic design:
//!
//! ```text
//! ui/
//! ├── atoms/      Button, TextField, FieldLabel, dot, pill
//! ├── molecules/  FormField (label + kontrol)
//! └── organisms/  ModalBackdrop (overlay + animasi modal)
//! ```
//!
//! Satu berkas per komponen. Organism yang butuh `AppState` (header,
//! sidebar, board) tetap tinggal di `features/` sebagai view fitur.
//!
//! Fitur tidak boleh menyalin gaya tombol/input sendiri; pakai komponen di
//! sini supaya jarak, warna, fokus, dan kursor tetap konsisten di seluruh
//! app.

pub mod atoms;
pub mod molecules;
pub mod organisms;

pub use atoms::{Button, FieldLabel, TextField, dot, pill};
pub use molecules::FormField;
pub use organisms::ModalBackdrop;

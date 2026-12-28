//! Molekul: gabungan beberapa atom menjadi satu unit bermakna.
//!
//! Satu berkas per komponen. Saat ini:
//! - [`FormField`] — label + kontrol apa pun (field teks, baris warna, grid
//!   ikon) dengan jarak yang sama di seluruh app.

mod form_field;

pub use form_field::FormField;

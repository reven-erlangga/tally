//! Atom: unit UI terkecil yang tidak bisa dipecah lagi.
//!
//! Satu berkas per komponen supaya tiap atom punya batas yang jelas:
//!
//! - [`Button`] — tombol dengan varian, ukuran, dan ikon opsional.
//! - [`TextField`] — cangkang field teks di sekitar entity `TextInput`.
//! - [`FieldLabel`] — label kecil uppercase di atas kontrol.
//! - [`dot`] / [`pill`] — penanda warna kecil untuk status, prioritas, tag.
//!
//! Semua atom mengambil [`ThemePalette`](crate::shared::theme::ThemePalette)
//! dari pemanggil (bukan membaca state global) supaya tetap murni, mudah
//! dites, dan otomatis mengikuti tema, aksen, serta mode RTL yang aktif.

mod button;
mod dot;
mod field_label;
mod pill;
mod text_field;

pub use button::Button;
pub use dot::dot;
pub use field_label::FieldLabel;
pub use pill::pill;
pub use text_field::TextField;

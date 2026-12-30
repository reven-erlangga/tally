//! Fitur vault: domain note, frontmatter, dan storage file `.md`.
//! Semua murni tanpa GPUI — `storage` membaca/menulis vault di disk,
//! `data` (seed) hanya dipakai vault kosong saat pertama kali jalan.

pub mod activity;
pub mod data;
pub mod frontmatter;
pub mod markdown;
pub mod note;
pub mod storage;

//! Katalog ikon proyek untuk pemilih ikon di modal "New project".
//!
//! Ikon berasal dari katalog Lucide yang di-embed `gpui-icons` dan dirender
//! lewat jalur SVG native GPUI (`lucide()`), aset yang sama dengan sidebar
//! dan Settings. GPUI Kit juga punya komponen `Icon` + `IconName` (101 ikon
//! komponen, dipakai tombol di header/editor), tetapi katalog Lucide penuh
//! jauh lebih kaya untuk identitas proyek, jadi pemilih ikon memakai itu.
//!
//! `Project` menyimpan **indeks** ke [`PROJECT_ICONS`], bukan tipe GPUI,
//! supaya model domain tetap murni dan nanti mudah dipersist ke frontmatter.

use gpui_icons::LucideIcon;

/// Urutan katalog = urutan grid pemilih ikon (8 kolom × 6 baris).
/// Ikon pertama (`Folder`) adalah default untuk proyek tanpa pilihan.
pub const PROJECT_ICONS: [LucideIcon; 48] = [
    LucideIcon::Folder,
    LucideIcon::Briefcase,
    LucideIcon::Rocket,
    LucideIcon::Star,
    LucideIcon::Heart,
    LucideIcon::Flag,
    LucideIcon::Target,
    LucideIcon::Sparkles,
    LucideIcon::ChartBar,
    LucideIcon::ChartColumn,
    LucideIcon::Package,
    LucideIcon::ShoppingCart,
    LucideIcon::Wallet,
    LucideIcon::Calendar,
    LucideIcon::Inbox,
    LucideIcon::Archive,
    LucideIcon::Code,
    LucideIcon::Terminal,
    LucideIcon::Cpu,
    LucideIcon::Server,
    LucideIcon::Database,
    LucideIcon::Globe,
    LucideIcon::Layers,
    LucideIcon::Puzzle,
    LucideIcon::Palette,
    LucideIcon::PenTool,
    LucideIcon::Camera,
    LucideIcon::Film,
    LucideIcon::Mic,
    LucideIcon::BookOpen,
    LucideIcon::Feather,
    LucideIcon::Compass,
    LucideIcon::Coffee,
    LucideIcon::Utensils,
    LucideIcon::Dumbbell,
    LucideIcon::Leaf,
    LucideIcon::Sprout,
    LucideIcon::Mountain,
    LucideIcon::Plane,
    LucideIcon::Truck,
    LucideIcon::GraduationCap,
    LucideIcon::FlaskConical,
    LucideIcon::Hammer,
    LucideIcon::Wrench,
    LucideIcon::Bug,
    LucideIcon::Boxes,
    LucideIcon::House,
    LucideIcon::Zap,
];

/// Indeks ikon default (`Folder`) — juga dipakai proyek yang dibuat
/// sebelum pemilih ikon ada.
pub const DEFAULT_ICON_INDEX: usize = 0;

/// Jumlah ikon di katalog.
pub const ICON_COUNT: usize = PROJECT_ICONS.len();

/// Ikon untuk indeks apa pun; indeks di luar rentang dibungkus ke katalog
/// sehingga data lama/rusak tidak pernah panic.
pub fn icon_at(index: usize) -> LucideIcon {
    PROJECT_ICONS[index % ICON_COUNT]
}

/// Normalisasi indeks simpanan ke rentang katalog (0..ICON_COUNT).
pub fn clamp_index(index: usize) -> usize {
    index % ICON_COUNT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_full_and_has_no_duplicates() {
        assert_eq!(ICON_COUNT, 48);
        for (ix, icon) in PROJECT_ICONS.iter().enumerate() {
            assert!(
                PROJECT_ICONS[..ix].iter().all(|other| other != icon),
                "ikon duplikat di indeks {ix}: {icon:?}"
            );
        }
    }

    #[test]
    fn every_catalog_icon_resolves_back_to_its_name() {
        for icon in PROJECT_ICONS {
            assert_eq!(
                LucideIcon::from_name(icon.canonical_name()),
                Some(icon),
                "nama kanonik harus bisa diparse balik: {icon}"
            );
        }
    }

    #[test]
    fn default_icon_is_the_folder_and_out_of_range_wraps() {
        assert_eq!(icon_at(DEFAULT_ICON_INDEX), LucideIcon::Folder);
        assert_eq!(icon_at(ICON_COUNT), LucideIcon::Folder);
        assert_eq!(icon_at(ICON_COUNT + 3), PROJECT_ICONS[3]);
        assert_eq!(clamp_index(ICON_COUNT + 3), 3);
        assert_eq!(clamp_index(3), 3);
    }
}

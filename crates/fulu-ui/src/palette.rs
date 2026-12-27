//! 内置配色板。
//!
//! 一块配色只需三件事：底色 `bg`、主色 `primary`、点缀色 `accent`。
//! 文字色、卡片色、描边色都由 [`crate::theme::Theme`] 按底色亮度推导，
//! 所以新增一套配色只要往 [`PALETTES`] 里加一行。

use egui::Color32;

/// 一套配色。`id` 用于配置文件与命令行，`name` 用于界面显示。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    /// 底色（深色系就是屏幕底，浅色系就是纸面）
    pub bg: Color32,
    /// 主色：数字、关键数值
    pub primary: Color32,
    /// 点缀色：冒号、描边、进度、高亮
    pub accent: Color32,
}

impl Palette {
    pub const fn new(id: &'static str, name: &'static str, bg: u32, primary: u32, accent: u32) -> Self {
        Self {
            id,
            name,
            bg: Color32::from_rgb((bg >> 16) as u8, (bg >> 8) as u8, bg as u8),
            primary: Color32::from_rgb((primary >> 16) as u8, (primary >> 8) as u8, primary as u8),
            accent: Color32::from_rgb((accent >> 16) as u8, (accent >> 8) as u8, accent as u8),
        }
    }
}

/// 默认配色（墨金）。
pub const DEFAULT: usize = 0;

/// 内置配色表。顺序即界面上色点的顺序。
pub static PALETTES: &[Palette] = &[
    Palette::new("mojin",     "墨金",       0x14161A, 0xD8B15C, 0x8C6B2F),
    Palette::new("yehang",    "夜航蓝墨",   0x121A24, 0x5B8FB9, 0x2F4A66),
    Palette::new("qingni",    "青霓",       0x081114, 0x22E0E0, 0x0E7C7C),
    Palette::new("hupo",      "琥珀",       0x140F08, 0xFFB347, 0x8A4B11),
    Palette::new("nuanhe",    "暖褐复古",   0x2B211A, 0xD9A05B, 0x8C5A2B),
    Palette::new("molve",     "墨绿黄铜",   0x14201A, 0xC9A227, 0x3E5C46),
    Palette::new("jiuhong",   "酒红米白",   0xF4EDE4, 0x7B2233, 0xB08A63),
    Palette::new("shenzi",    "深紫霓虹",   0x140B22, 0xB15CFF, 0xE040FB),
    Palette::new("wuqing",    "午夜青橙",   0x0E1620, 0xFF8A3D, 0x2E8B9A),
    Palette::new("meihong",   "电光玫红",   0x120A12, 0xFF3E9E, 0x7A1E5C),
    Palette::new("wulan",     "雾蓝岩灰",   0xEDEFF2, 0x3A5A78, 0x8A98A6),
    Palette::new("shuweicao", "鼠尾草绿",   0xEFF2EC, 0x5C7F62, 0xA3B59A),
    Palette::new("yanmai",    "燕麦米杏",   0xF6EFE2, 0xB07B45, 0xD8C3A0),
    Palette::new("kelaiyin",  "克莱因蓝",   0x0A1A4A, 0x2F5BFF, 0x00D2FF),
];

/// 按 `id` 或中文名查，返回下标。
pub fn index_of(key: &str) -> Option<usize> {
    let k = key.trim();
    if k.is_empty() {
        return None;
    }
    if let Ok(n) = k.parse::<usize>() {
        return (n < PALETTES.len()).then_some(n);
    }
    PALETTES
        .iter()
        .position(|p| p.id.eq_ignore_ascii_case(k) || p.name == k)
}

/// 按下标取，越界回落到默认。
pub fn get(i: usize) -> &'static Palette {
    PALETTES.get(i).unwrap_or(&PALETTES[DEFAULT])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_by_name_and_id() {
        assert_eq!(index_of("青霓"), Some(2));
        assert_eq!(index_of("qingni"), Some(2));
        assert_eq!(index_of("2"), Some(2));
        assert_eq!(index_of("不存在"), None);
        assert_eq!(get(999).id, "mojin");
    }
}

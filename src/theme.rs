//! 主题配色与背景
//!
//! 6 套主题与《福禄写作 主题配色》表同源，`id` 即表里 `plugin.json` 的 `theme` 字段，
//! 换主题只改配色常量，不动排版。默认「夜航墨蓝」沿用原来的深蓝基调。

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::{Color32, Painter, Rect, Shape, Stroke};

#[derive(Clone, Copy)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub light: bool,
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    pub txt: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub warm: Color32,
    pub good: Color32,
    pub bad: Color32,
}

impl Theme {
    const fn new(
        id: &'static str,
        name: &'static str,
        light: bool,
        bg_top: u32,
        bg_bottom: u32,
        txt: u32,
        muted: u32,
        dim: u32,
        accent: u32,
        warm: u32,
        good: u32,
        bad: u32,
    ) -> Self {
        Self {
            id,
            name,
            light,
            bg_top: Color32::from_rgb((bg_top >> 16) as u8, (bg_top >> 8) as u8, bg_top as u8),
            bg_bottom: Color32::from_rgb(
                (bg_bottom >> 16) as u8,
                (bg_bottom >> 8) as u8,
                bg_bottom as u8,
            ),
            txt: Color32::from_rgb((txt >> 16) as u8, (txt >> 8) as u8, txt as u8),
            muted: Color32::from_rgb((muted >> 16) as u8, (muted >> 8) as u8, muted as u8),
            dim: Color32::from_rgb((dim >> 16) as u8, (dim >> 8) as u8, dim as u8),
            accent: Color32::from_rgb((accent >> 16) as u8, (accent >> 8) as u8, accent as u8),
            warm: Color32::from_rgb((warm >> 16) as u8, (warm >> 8) as u8, warm as u8),
            good: Color32::from_rgb((good >> 16) as u8, (good >> 8) as u8, good as u8),
            bad: Color32::from_rgb((bad >> 16) as u8, (bad >> 8) as u8, bad as u8),
        }
    }
}

pub const ALL: [Theme; 6] = [
    Theme::new(
        "yehangmolan", "夜航墨蓝", false, 0x0E1420, 0x1E2A3A, 0xE6EDF5, 0xA8B6C7, 0x718090, 0x4C9AFF,
        0xE0A94A, 0x5FB477, 0xE06C75,
    ),
    Theme::new(
        "mojin", "墨金", false, 0x110F0E, 0x211D1A, 0xEAE0CE, 0xBFB39C, 0x928676, 0xCEA460,
        0xE0BA80, 0x609E70, 0xBE4838,
    ),
    Theme::new(
        "wuyezi", "午夜紫", false, 0x161320, 0x282338, 0xE8E6F0, 0xB0AAC6, 0x827C96, 0xA78BFA,
        0xE0A94A, 0x5FB477, 0xE06C75,
    ),
    Theme::new(
        "shimocheng", "石墨橙", false, 0x141414, 0x262628, 0xEDEDED, 0xB4B4B8, 0x7E7E84, 0xE08A3C,
        0xFFB870, 0x6FBF73, 0xE06C75,
    ),
    Theme::new(
        "yunbailan", "云白蓝", true, 0xF7F9FC, 0xE3E9F2, 0x1F2A37, 0x55606E, 0x7B8593, 0x3A66D8,
        0xB8621F, 0x3F7A4F, 0xB84A43,
    ),
    Theme::new(
        "songmolv", "松墨绿", true, 0xF4F8F2, 0xDAE7D5, 0x1F2B22, 0x4E5C50, 0x74836F, 0x37704A,
        0xB8621F, 0x3F7A4F, 0xB3483F,
    ),
];

/// 墨水屏专用「水墨」：只留黑白灰，纯色不渐变
pub const EINK: Theme = Theme::new(
    "eink", "水墨", true, 0xF7F6F2, 0xF7F6F2, 0x0E0E0E, 0x2B2B2B, 0x4D4D4D, 0x000000,
    0x222222, 0x141414, 0x000000,
);

static CUR: AtomicUsize = AtomicUsize::new(0);

pub fn index() -> usize {
    CUR.load(Ordering::Relaxed) % ALL.len()
}

pub fn set(i: usize) {
    if crate::eink::on() {
        return;
    }
    CUR.store(i % ALL.len(), Ordering::Relaxed);
}

pub fn cur() -> &'static Theme {
    if crate::eink::on() {
        return &EINK;
    }
    &ALL[index()]
}

pub fn by_id(id: &str) -> Option<usize> {
    ALL.iter().position(|t| t.id == id)
}

/* ---------- 取色快捷方式 ---------- */

pub fn txt() -> Color32 {
    cur().txt
}

pub fn muted() -> Color32 {
    cur().muted
}

pub fn dim() -> Color32 {
    cur().dim
}

pub fn accent() -> Color32 {
    cur().accent
}

pub fn warm() -> Color32 {
    cur().warm
}

pub fn good() -> Color32 {
    cur().good
}

pub fn bad() -> Color32 {
    cur().bad
}

/// 老黄历的「朱红」：日期大字、红带、生肖徽标都用它
/// 墨水屏上变墨色，红会糊成一团灰
pub fn seal() -> Color32 {
    if crate::eink::on() {
        return Color32::from_gray(0x1A);
    }
    if cur().light {
        Color32::from_rgb(0xB2, 0x45, 0x3B)
    } else {
        Color32::from_rgb(0xC6, 0x5D, 0x4E)
    }
}

/// 平日的松绿：周一到周五的横带用它（比 good() 压暗，好托米白字）
pub fn moss() -> Color32 {
    if crate::eink::on() {
        return Color32::from_gray(0x46);
    }
    if cur().light {
        Color32::from_rgb(0x33, 0x66, 0x43)
    } else {
        Color32::from_rgb(0x3A, 0x76, 0x50)
    }
}

/// 红带上的米白字
pub fn cream() -> Color32 {
    Color32::from_rgb(0xFA, 0xF4, 0xEA)
}

pub fn cream_alpha(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(0xFA, 0xF4, 0xEA, alpha)
}

/// 卡片 / 格子叠加色：深色主题铺白，浅色主题铺黑
pub fn ink(alpha: u8) -> Color32 {
    if cur().light {
        Color32::from_rgba_unmultiplied(0, 0, 0, alpha)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
    }
}

pub fn accent_alpha(alpha: u8) -> Color32 {
    let c = cur().accent;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

pub fn card_stroke() -> Color32 {
    // 墨水屏：半透明描边混出来太浅，直接用实色中灰
    if crate::eink::on() {
        return Color32::from_gray(0x8A);
    }
    ink(38)
}

/// 把当前主题灌进 egui 的 Visuals（按钮、输入框等原生控件跟着变）
pub fn apply(ctx: &egui::Context) {
    let t = cur();
    let mut v = if t.light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = t.bg_top;
    v.window_fill = t.bg_bottom;
    v.extreme_bg_color = t.bg_top;
    v.override_text_color = Some(t.txt);
    v.hyperlink_color = t.accent;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, card_stroke());
    v.selection.bg_fill = accent_alpha(70);
    if crate::eink::on() {
        // 墨水屏：按钮要有实描边才看得出是按钮，反色用纯黑白最干净
        v.window_fill = Color32::WHITE;
        v.panel_fill = t.bg_top;
        v.widgets.noninteractive.bg_fill = Color32::WHITE;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.4, card_stroke());
        v.widgets.inactive.bg_fill = Color32::from_gray(0xEE);
        v.widgets.inactive.bg_stroke = Stroke::new(1.4, Color32::from_gray(0x55));
        v.widgets.active.bg_fill = Color32::from_gray(0xD6);
        v.widgets.active.bg_stroke = Stroke::new(1.8, Color32::BLACK);
        v.widgets.hovered.bg_fill = Color32::from_gray(0xE2);
        v.widgets.hovered.bg_stroke = Stroke::new(1.6, Color32::from_gray(0x20));
        v.selection.bg_fill = Color32::from_gray(0xCC);
        v.selection.stroke = Stroke::new(1.2, Color32::BLACK);
    }
    ctx.set_theme(if t.light {
        egui::ThemePreference::Light
    } else {
        egui::ThemePreference::Dark
    });
    ctx.set_visuals(v);
}

/// 背景渐变（左上 → 右下，两段插值）
pub fn background(painter: &Painter, rect: Rect) {
    let t = cur();
    // 墨水屏：渐变会变成一条条灰阶带，直接铺纯色
    if crate::eink::on() {
        painter.rect_filled(rect, 0.0, t.bg_top);
        return;
    }
    let mix = |f: f32| {
        let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * f) as u8;
        Color32::from_rgb(
            l(t.bg_top.r(), t.bg_bottom.r()),
            l(t.bg_top.g(), t.bg_bottom.g()),
            l(t.bg_top.b(), t.bg_bottom.b()),
        )
    };
    let mid = mix(0.55);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), t.bg_top);
    mesh.colored_vertex(rect.right_top(), mix(0.18));
    mesh.colored_vertex(rect.right_bottom(), t.bg_bottom);
    mesh.colored_vertex(rect.left_bottom(), mid);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/* ---------- 记住上次选择的主题 ---------- */

/// 配置目录：%APPDATA%\fululaohuangli
pub fn cfg_dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))?;
    Some(base.join("fululaohuangli"))
}

fn cfg_path() -> Option<PathBuf> {
    cfg_dir().map(|d| d.join("theme.txt"))
}

pub fn load_saved() -> Option<usize> {
    let p = cfg_path()?;
    let s = std::fs::read_to_string(p).ok()?;
    by_id(s.trim())
}

pub fn save() {
    if let Some(p) = cfg_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, cur().id);
    }
}
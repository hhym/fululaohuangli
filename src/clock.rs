//! 时间显示：三种时钟结构（数码管 / 翻页 / 发光）+ 十三套发光配色
//!
//! 结构点卡片右上角切换，发光配色点卡片下方色点切换，
//! 选择记在 `%APPDATA%\fululaohuangli\clock.txt`，形如 `glow:3`。
//! 数码管不用字体，直接用圆角矩形拼 a–g 七段，尺寸随卡片宽度缩放。

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use chrono::{Datelike, Local, Timelike};
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use lunar_rust::lunar::LunarRefHelper;
use lunar_rust::solar::{self, SolarRefHelper};

use crate::theme;

/// 时钟结构；下标即持久化的前半段
pub const STYLES: [&str; 3] = ["数码管", "翻页", "发光"];
const SEG: u8 = 0;
const FLIP: u8 = 1;
const GLOW: u8 = 2;
const SEG_I: usize = SEG as usize;
const FLIP_I: usize = FLIP as usize;
const GLOW_I: usize = GLOW as usize;

const UNSET: u8 = 255;
static STYLE: AtomicU8 = AtomicU8::new(UNSET);
static PALETTE: AtomicU8 = AtomicU8::new(UNSET);

/// 一套发光配色：主色点数字，背景作屏幕，点缀色点冒号与描边
pub struct Pal {
    pub name: &'static str,
    pub key: &'static str,
    pub primary: u32,
    pub bg: u32,
    pub accent: u32,
    /// 每位数字坐在一块暗牌上（琥珀那版）
    pub tiles: bool,
}

const fn pal(
    name: &'static str,
    key: &'static str,
    primary: u32,
    bg: u32,
    accent: u32,
    tiles: bool,
) -> Pal {
    Pal {
        name,
        key,
        primary,
        bg,
        accent,
        tiles,
    }
}

/// 前两套是先前手调的霓虹 / 琥珀，其余十一套按《表格_20261205》配色表
pub const PALS: [Pal; 13] = [
    pal("青霓", "cyan", 0x7C_EF_E6, 0x05_0B_11, 0xDE_FD_F8, false),
    pal("琥珀", "amber", 0xFF_A5_45, 0x0A_07_04, 0xFF_D3_93, true),
    pal("暖褐复古", "nuanhe", 0x8B_5E_3C, 0xF5_EF_E6, 0xC9_A2_27, false),
    pal("墨绿黄铜", "molv", 0x2F_4F_3E, 0xED_E6_D6, 0xB0_8D_57, false),
    pal("酒红米白", "jiuhong", 0x7B_2D_3B, 0xF7_F1_E8, 0xD4_A3_73, false),
    pal("深紫霓虹", "shenzi", 0x7B_2F_F7, 0x0D_0B_1A, 0x00_E5_FF, false),
    pal("午夜青橙", "wuye", 0xFF_6B_4A, 0x10_18_27, 0x39_D5_E5, false),
    pal("电光玫红", "meihong", 0xFF_2E_88, 0x14_10_18, 0x7D_F9_FF, false),
    pal("雾蓝岩灰", "wulan", 0x6B_8C_AE, 0xF4_F6_F8, 0xC9_A2_27, false),
    pal("鼠尾草绿", "shuwei", 0x7A_9A_7E, 0xF3_F5_F0, 0xD9_B4_8F, false),
    pal("燕麦米杏", "yanmai", 0xC8_A9_8A, 0xFA_F6_F0, 0x8B_5E_3C, false),
    pal("克莱因蓝", "kelaiyin", 0x00_2F_A7, 0xF7_F7_F2, 0xFF_B3_00, false),
    pal("番茄红靛蓝", "fanqie", 0xE6_39_46, 0xFF_F8_F0, 0x45_7B_9D, false),
];

pub fn style() -> usize {
    let v = STYLE.load(Ordering::Relaxed);
    if v != UNSET {
        return v as usize;
    }
    let (st, pl) = initial_state();
    STYLE.store(st, Ordering::Relaxed);
    PALETTE.store(pl, Ordering::Relaxed);
    st as usize
}

pub fn palette() -> usize {
    let _ = style();
    PALETTE.load(Ordering::Relaxed) as usize % PALS.len()
}

pub fn set_style(i: usize) {
    let i = i.min(STYLES.len() - 1);
    STYLE.store(i as u8, Ordering::Relaxed);
    save_state();
}

pub fn set_palette(i: usize) {
    PALETTE.store((i % PALS.len()) as u8, Ordering::Relaxed);
    save_state();
}

fn cfg_path() -> Option<PathBuf> {
    theme::cfg_dir().map(|d| d.join("clock.txt"))
}

/// `glow:3` / `seg` / `flip` / `发光:3` / 配色名，都认
fn parse_token(v: &str) -> Option<(u8, u8)> {
    let t = v.trim();
    match t {
        "seg" | "digital" | "数码管" => return Some((SEG, 0)),
        "flip" | "翻页" | "card" => return Some((FLIP, 0)),
        "glow" | "发光" | "neon" => return Some((GLOW, 0)),
        "cyan" | "青霓" => return Some((GLOW, 0)),
        "amber" | "琥珀" => return Some((GLOW, 1)),
        // 0.5.0 的旧下标：0 数码管 / 1 青霓 / 2 琥珀 / 3 翻页
        "0" => return Some((SEG, 0)),
        "1" => return Some((GLOW, 0)),
        "2" => return Some((GLOW, 1)),
        "3" => return Some((FLIP, 0)),
        _ => {}
    }
    if let Some(n) = t
        .strip_prefix("glow:")
        .or_else(|| t.strip_prefix("发光:"))
    {
        if let Ok(i) = n.trim().parse::<usize>() {
            if i < PALS.len() {
                return Some((GLOW, i as u8));
            }
        }
    }
    PALS.iter()
        .position(|p| p.name == t || p.key.eq_ignore_ascii_case(t))
        .map(|i| (GLOW, i as u8))
}

fn initial_state() -> (u8, u8) {
    for a in std::env::args() {
        if let Some(v) = a.strip_prefix("--clock=") {
            if let Some(s) = parse_token(v) {
                return s;
            }
        }
    }
    cfg_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| parse_token(&s))
        .unwrap_or((SEG, 0))
}

fn save_state() {
    if let Some(p) = cfg_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body = match STYLE.load(Ordering::Relaxed) {
            SEG => "seg".to_string(),
            FLIP => "flip".to_string(),
            _ => format!("glow:{}", PALETTE.load(Ordering::Relaxed)),
        };
        let _ = std::fs::write(p, body);
    }
}

pub struct Clock {
    /// 24 小时制，如 13:24:32
    pub time: String,
    /// 午时
    pub shichen: String,
    /// 时干支，如 庚午
    pub gz: String,
    /// 时辰值神，如 天刑（凶）
    pub shen: String,
}

pub fn now() -> Clock {
    let n = Local::now();
    let sol = solar::from_ymdhms(
        n.year() as i64,
        n.month() as i64,
        n.day() as i64,
        n.hour() as i64,
        n.minute() as i64,
        n.second() as i64,
    );
    let lu = sol.get_lunar();
    Clock {
        time: n.format("%H:%M:%S").to_string(),
        shichen: format!("{}时", lu.get_time_zhi()),
        gz: lu.get_time_in_gan_zhi(),
        shen: format!(
            "{}（{}）",
            lu.get_time_tian_shen(),
            lu.get_time_tian_shen_luck()
        ),
    }
}

/* ---------- 七段数码管 ---------- */

/// a b c d e f g
const SEGS: [[bool; 7]; 10] = [
    [true, true, true, true, true, true, false],      // 0
    [false, true, true, false, false, false, false],  // 1
    [true, true, false, true, true, false, true],     // 2
    [true, true, true, true, false, false, true],     // 3
    [false, true, true, false, false, true, true],    // 4
    [true, false, true, true, false, true, true],     // 5
    [true, false, true, true, true, true, true],      // 6
    [true, true, true, false, false, false, false],   // 7
    [true, true, true, true, true, true, true],       // 8
    [true, true, true, true, false, true, true],      // 9
];

fn digit(p: &egui::Painter, origin: Pos2, w: f32, h: f32, t: f32, d: u8, color: Color32) {
    let on = SEGS[(d as usize).min(9)];
    let (lx, rx) = (origin.x + t * 0.5, origin.x + w - t * 0.5);
    let (ty, by) = (origin.y + t * 0.5, origin.y + h - t * 0.5);
    let cy = origin.y + h * 0.5;
    // 段与段之间留一条缝，别让竖段和横段粘在一起
    let gap = t * 0.30;
    let round = CornerRadius::same((t * 0.5).max(1.0) as u8);

    let hbar = |y: f32| {
        let rect = Rect::from_min_max(
            pos2(lx + gap, y - t * 0.5),
            pos2(rx - gap, y + t * 0.5),
        );
        p.rect_filled(rect, round, color);
    };
    let vbar = |x: f32, ya: f32, yb: f32| {
        let rect = Rect::from_min_max(pos2(x - t * 0.5, ya), pos2(x + t * 0.5, yb));
        p.rect_filled(rect, round, color);
    };

    if on[0] {
        hbar(ty);
    }
    if on[1] {
        vbar(rx, ty + gap, cy - gap);
    }
    if on[2] {
        vbar(rx, cy + gap, by - gap);
    }
    if on[3] {
        hbar(by);
    }
    if on[4] {
        vbar(lx, cy + gap, by - gap);
    }
    if on[5] {
        vbar(lx, ty + gap, cy - gap);
    }
    if on[6] {
        hbar(cy);
    }
}

fn colon(p: &egui::Painter, x: f32, cy: f32, h: f32, t: f32, color: Color32) {
    let s = t * 1.1;
    let round = CornerRadius::same((s * 0.4).max(1.0) as u8);
    for dy in [-h * 0.19, h * 0.19] {
        p.rect_filled(
            Rect::from_center_size(pos2(x, cy + dy), vec2(s, s)),
            round,
            color,
        );
    }
}

/// 画 HH:MM:SS，整组水平居中于 center
fn draw_time(p: &egui::Painter, text: &str, center: Pos2, s: f32, color: Color32) {
    let (dw, dh, cw, gap) = (41.0 * s, 74.0 * s, 18.0 * s, 11.0 * s);
    let t = dh * 0.115;
    let n = text.chars().count() as f32;
    let digits = text.chars().filter(|c| c.is_ascii_digit()).count() as f32;
    let colons = n - digits;
    let total = digits * dw + colons * cw + (n - 1.0) * gap;
    let mut x = center.x - total * 0.5;
    let y = center.y - dh * 0.5;
    for (i, ch) in text.chars().enumerate() {
        if i > 0 {
            x += gap;
        }
        if ch == ':' {
            colon(p, x + cw * 0.5, center.y, dh, t, color);
            x += cw;
        } else if let Some(d) = ch.to_digit(10) {
            digit(p, pos2(x, y), dw, dh, t, d as u8, color);
            x += dw;
        }
    }
}

/* ---------- 卡片 ---------- */

/// 首屏时钟卡：本地时间 · 三种结构 + 十三套配色，都能点
pub fn hero(ui: &mut egui::Ui) {
    let c = now();
    let cur = style();
    let pi = palette();
    let w = ui.available_width().min(640.0);
    let frame = egui::Frame::new()
        .fill(theme::ink(12))
        .stroke(Stroke::new(1.0, theme::card_stroke()))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin::symmetric(18, 10));

    frame.show(ui, |ui| {
        ui.set_min_width(w - 36.0);
        ui.set_max_width(w - 36.0);

        ui.horizontal(|ui| {
            let title = if cur == GLOW_I {
                format!("本地时间 · {}", PALS[pi].name)
            } else {
                "本地时间".to_string()
            };
            ui.label(egui::RichText::new(title).size(10.5).color(theme::dim()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for i in (0..STYLES.len()).rev() {
                    let on = i == cur;
                    if ui
                        .selectable_label(
                            on,
                            egui::RichText::new(STYLES[i]).size(10.0).color(if on {
                                theme::txt()
                            } else {
                                theme::dim()
                            }),
                        )
                        .clicked()
                    {
                        set_style(i);
                    }
                }
            });
        });

        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), Sense::hover());
        let p = ui.painter().clone();
        // 六位数字 + 两个冒号在 s=1 时正好 359 宽，按可用宽度反算就不会两侧被裁
        let s = ((rect.width() - 4.0) / 359.0).clamp(0.42, 1.12);
        if std::env::args().any(|a| a == "--segs") {
            draw_time(&p, "0123456789", rect.center(), s, theme::txt());
        } else {
            match cur {
                GLOW_I => draw_glow(&p, &c.time, rect, s, &PALS[pi]),
                FLIP_I => draw_flip(&p, &c.time, rect.center(), s),
                _ => draw_time(&p, &c.time, rect.center(), s, theme::txt()),
            }
        }
        ui.add_space(3.0);
        palette_strip(ui, cur, pi);
        ui.add_space(1.0);
    });
}

/// 配色色点条：一圈小圆点，点谁换谁（顺带切到发光结构）
fn palette_strip(ui: &mut egui::Ui, cur: usize, pi: usize) {
    let n = PALS.len();
    let dot = 13.0;
    let gap = 7.0;
    let total = n as f32 * dot + (n - 1) as f32 * gap;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(((ui.available_width() - total) * 0.5).max(0.0));
        let p = ui.painter().clone();
        for i in 0..n {
            let (r, resp) = ui.allocate_exact_size(vec2(dot, dot), Sense::click());
            let c = r.center();
            let on = i == pi && cur == GLOW_I;
            if on {
                p.circle_stroke(c, dot * 0.5, Stroke::new(1.1, theme::txt().gamma_multiply(0.9)));
            }
            p.circle_filled(c, dot * (if on { 0.36 } else { 0.32 }), rgb(PALS[i].primary));
            let resp = resp.on_hover_text(PALS[i].name);
            if resp.clicked() {
                set_palette(i);
                set_style(GLOW_I);
            }
        }
    });
}

/* ---------- 发光屏（十三套配色共用一套画法） ---------- */

fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn mix(a: Color32, b: Color32, f: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// 粗估亮度，判断这套配色是深屏还是浅屏
fn lum(c: Color32) -> f32 {
    (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0
}

/// 主色点亮数字、背景当屏幕、点缀色点冒号与描边；tiles 为真时每位数字加一块牌
fn draw_glow(p: &egui::Painter, time: &str, rect: Rect, s: f32, pal: &Pal) {
    let bg = rgb(pal.bg);
    let glow = rgb(pal.primary);
    let accent = rgb(pal.accent);
    let dark = lum(bg) < 0.5;
    // 字芯：深屏往白里提亮，浅屏往黑里压深，保证压在背景上看得清
    let hot = if dark {
        mix(glow, Color32::WHITE, 0.55)
    } else {
        mix(glow, Color32::BLACK, 0.22)
    };
    let tiles = pal.tiles;
    let tile_bg = if dark {
        mix(bg, glow, 0.07)
    } else {
        mix(bg, glow, 0.10)
    };

    let screen = rect.shrink2(vec2(4.0 * s, 3.0 * s));
    let r = CornerRadius::same((10.0 * s) as u8);
    p.rect_filled(screen, r, bg);
    p.rect_stroke(
        screen,
        r,
        Stroke::new(1.0, glow.gamma_multiply(if dark { 0.22 } else { 0.30 })),
        StrokeKind::Inside,
    );

    // 字号 58：算上辉光那几层也不会顶到屏幕上下沿
    let size = if tiles { 44.0 * s } else { 58.0 * s };
    let f = egui::FontId::proportional(size);
    let mut cell: f32 = 0.0;
    for d in ["0", "8"] {
        cell = cell.max(
            p.layout_no_wrap(d.to_string(), f.clone(), Color32::WHITE)
                .size()
                .x,
        );
    }
    cell += 3.0 * s;

    let gap = if tiles { 7.0 * s } else { 0.0 };
    let colon_cell = if tiles { 13.0 * s } else { cell * 0.40 };
    let total = 6.0 * (cell + gap) + 2.0 * (colon_cell + gap) - gap;
    let mut x = rect.center().x - total * 0.5;
    let cy = rect.center().y;
    let tile_h = rect.height() * 0.93;
    let tile_r = CornerRadius::same((7.0 * s) as u8);

    let glow_a = |a: u8| Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), a);
    let acc_a = |a: u8| Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), a);

    for ch in time.chars() {
        if ch == ':' {
            let cx = x + colon_cell * 0.5;
            for dy in [-0.16f32, 0.16] {
                let c = pos2(cx, cy + size * dy);
                for (k, a) in [(3.2, 30u8), (2.1, 80), (1.4, 130)] {
                    if tiles {
                        p.circle_filled(c, 2.2 * s * k, acc_a(a));
                    } else {
                        p.rect_filled(
                            Rect::from_center_size(c, vec2(2.8 * s * k, 2.8 * s * k)),
                            CornerRadius::same(1),
                            acc_a(a),
                        );
                    }
                }
                if tiles {
                    p.circle_filled(c, 2.2 * s, accent);
                } else {
                    p.rect_filled(
                        Rect::from_center_size(c, vec2(2.8 * s, 2.8 * s)),
                        CornerRadius::same(1),
                        accent,
                    );
                }
            }
            x += colon_cell + gap;
        } else {
            let cx = x + cell * 0.5;
            if tiles {
                let tile = Rect::from_center_size(pos2(cx, cy), vec2(cell * 1.18, tile_h));
                p.rect_filled(tile, tile_r, tile_bg);
                p.rect_stroke(
                    tile,
                    tile_r,
                    Stroke::new(1.0, glow.gamma_multiply(0.22)),
                    StrokeKind::Inside,
                );
            }
            for (k, a) in [(1.55f32, 10u8), (1.34, 22), (1.20, 46), (1.09, 104)] {
                p.text(
                    pos2(cx, cy),
                    Align2::CENTER_CENTER,
                    ch.to_string(),
                    egui::FontId::proportional(size * k),
                    glow_a(a),
                );
            }
            p.text(pos2(cx, cy), Align2::CENTER_CENTER, ch.to_string(), f.clone(), hot);
            x += cell + gap;
        }
    }
}

/* ---------- 皮肤三：翻页卡 ---------- */

fn draw_flip(p: &egui::Painter, time: &str, center: Pos2, s: f32) {
    let tw = 47.0 * s;
    let th = 70.0 * s;
    let colon_w = 14.0 * s;
    let gap = 7.0 * s;
    let digits = time.chars().filter(|c| c.is_ascii_digit()).count() as f32;
    let cols = time.chars().filter(|c| *c == ':').count() as f32;
    let total = digits * tw + cols * colon_w + (digits + cols - 1.0) * gap;
    let mut x = center.x - total * 0.5;
    let top = center.y - th * 0.5;
    let r = CornerRadius::same((9.0 * s) as u8);

    for (i, ch) in time.chars().enumerate() {
        if i > 0 {
            x += gap;
        }
        if ch == ':' {
            let cx = x + colon_w * 0.5;
            for dy in [-0.17f32, 0.17] {
                p.circle_filled(pos2(cx, center.y + th * dy), 3.4 * s, theme::dim());
            }
            x += colon_w;
        } else {
            let tile = Rect::from_min_size(pos2(x, top), vec2(tw, th));
            p.rect_filled(tile, r, theme::ink(16));
            p.rect_stroke(
                tile,
                r,
                Stroke::new(1.0, theme::card_stroke()),
                StrokeKind::Inside,
            );
            // 翻页钟那道中缝
            p.line_segment(
                [
                    pos2(tile.left() + 1.0, tile.center().y),
                    pos2(tile.right() - 1.0, tile.center().y),
                ],
                Stroke::new(1.0, theme::ink(22)),
            );
            p.text(
                tile.center(),
                Align2::CENTER_CENTER,
                ch.to_string(),
                egui::FontId::proportional(42.0 * s),
                theme::txt(),
            );
            x += tw;
        }
    }
}

/// 底部细条：时间 + 时辰干支 + 值神
pub fn footnote() -> String {
    let c = now();
    format!("{}　{} {}　{}", c.time, c.shichen, c.gz, c.shen)
}
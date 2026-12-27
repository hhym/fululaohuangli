//! 时钟卡：三种时间显示样式（数码管 / 翻页 / 发光）+ 配色色点。
//!
//! 数码管是自绘七段，翻页是「一位一张卡」，发光是深底叠几层半透明字。
//! 三样都只用 `Theme` 取色，换配色自动跟着走。

use chrono::{Local, Timelike};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Layout, RichText, Sense, Stroke, Ui, Vec2};

use fulu_ui::prelude::*;
use fulu_ui::widgets;

/// 时间显示样式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClockStyle {
    Digital,
    Flip,
    Glow,
}

impl ClockStyle {
    pub fn id(self) -> &'static str {
        match self {
            ClockStyle::Digital => "digital",
            ClockStyle::Flip => "flip",
            ClockStyle::Glow => "glow",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ClockStyle::Digital => "数码管",
            ClockStyle::Flip => "翻页",
            ClockStyle::Glow => "发光",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "digital" | "数码管" | "seg" => Some(ClockStyle::Digital),
            "flip" | "翻页" | "card" => Some(ClockStyle::Flip),
            "glow" | "发光" | "neon" => Some(ClockStyle::Glow),
            _ => None,
        }
    }

    pub const ALL: [ClockStyle; 3] = [ClockStyle::Digital, ClockStyle::Flip, ClockStyle::Glow];
}

/// 七段码：a 上、b 右上、c 右下、d 下、e 左下、f 左上、g 中
fn segments(d: u8) -> [bool; 7] {
    match d {
        0 => [true, true, true, true, true, true, false],
        1 => [false, true, true, false, false, false, false],
        2 => [true, true, false, true, true, false, true],
        3 => [true, true, true, true, false, false, true],
        4 => [false, true, true, false, false, true, true],
        5 => [true, false, true, true, false, true, true],
        6 => [true, false, true, true, true, true, true],
        7 => [true, true, true, false, false, false, false],
        8 => [true, true, true, true, true, true, true],
        9 => [true, true, true, true, false, true, true],
        _ => [false; 7],
    }
}

/// 画一位七段数字
fn seg_digit(p: &egui::Painter, r: egui::Rect, d: u8, on: Color32, off: Color32) {
    let t = (r.height() * 0.12).max(3.0);
    let segs = segments(d);
    let inset = t * 0.35; // 横段两端缩一点，看着像一根根灯管
    let join = t * 0.14; // 竖段与横段接缝，太小会断开，太大会糊成一块
    let corner = CornerRadius::same((t * 0.45).max(1.0) as u8);

    let hseg = |p: &egui::Painter, y: f32, lit: bool| {
        let rect = egui::Rect::from_min_max(
            egui::pos2(r.left() + inset, y),
            egui::pos2(r.right() - inset, y + t),
        );
        p.rect_filled(rect, corner, if lit { on } else { off });
    };
    let vseg = |p: &egui::Painter, x: f32, y0: f32, y1: f32, lit: bool| {
        let rect = egui::Rect::from_min_max(
            egui::pos2(x, y0 + join),
            egui::pos2(x + t, y1 - join),
        );
        p.rect_filled(rect, corner, if lit { on } else { off });
    };

    let top = r.top();
    let mid = r.center().y - t * 0.5;
    let bot = r.bottom();
    let xl = r.left();
    let xr = r.right() - t;

    hseg(p, top, segs[0]);
    hseg(p, mid, segs[6]);
    hseg(p, bot - t, segs[3]);
    // 上竖段：顶到中横段上沿；下竖段：从中横段下沿到底横段下沿
    let up_end = mid + t * 0.5;
    vseg(p, xr, top, up_end, segs[1]);
    vseg(p, xr, up_end, bot, segs[2]);
    vseg(p, xl, up_end, bot, segs[4]);
    vseg(p, xl, top, up_end, segs[5]);
}

/// 冒号两点
fn seg_colon(p: &egui::Painter, r: egui::Rect, on: Color32) {
    let rad = (r.height() * 0.065).max(2.5);
    for fy in [0.31, 0.69] {
        p.circle_filled(
            egui::pos2(r.center().x, r.top() + r.height() * fy),
            rad,
            on,
        );
    }
}

/// 12:34:56 拆成字符
fn chars_of(h: u32, m: u32, s: u32) -> Vec<char> {
    format!("{:02}{:02}{:02}", h, m, s).chars().collect()
}

/// 数码管样式
fn draw_digital(ui: &mut Ui, th: &Theme, hms: &[char]) {
    // 高度按可用宽度反算：6 位数 + 2 个冒号一共 4.08 份高，
    // 否则窄屏（360 逻辑点）时整排数字会横着飙出卡片。
    let narrow = fulu_ui::narrow(ui);
    let gap = if narrow { 4.0 } else { 7.0 };
    let avail = ui.available_width().max(140.0);
    let height = ((avail - gap * 7.0) / 4.08).clamp(46.0, 100.0);
    let dw = height * 0.58;
    let cw = height * 0.30;
    let full = dw * 6.0 + cw * 2.0 + gap * 7.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full, height), Sense::hover());
    let p = ui.painter();
    let on = th.primary;
    // 浅纸底上暗段会变成一块块白豆腐，干脆不画；深底才留一点余晖
    let off = if util::is_light(th.bg) {
        Color32::TRANSPARENT
    } else {
        util::alpha(th.primary, 26)
    };

    let mut x = rect.left();
    for (i, ch) in hms.iter().enumerate() {
        if i == 2 || i == 4 {
            seg_colon(
                p,
                egui::Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(cw, height)),
                on,
            );
            x += cw + gap;
        }
        let d = ch.to_digit(10).unwrap_or(0) as u8;
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(dw, height));
        seg_digit(p, r, d, on, off);
        x += dw + gap;
    }
}

/// 翻页样式：一位一张小卡，中间一道分界
fn draw_flip(ui: &mut Ui, th: &Theme, hms: &[char]) {
    let narrow = fulu_ui::narrow(ui);
    let gap = if narrow { 4.0 } else { 8.0 };
    let avail = ui.available_width().max(140.0);
    let height = ((avail - gap * 7.0) / 4.32).clamp(44.0, 96.0);
    let dw = height * 0.62;
    let cw = height * 0.30;
    let full = dw * 6.0 + cw * 2.0 + gap * 7.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full, height), Sense::hover());
    let p = ui.painter();

    let mut x = rect.left();
    for (i, ch) in hms.iter().enumerate() {
        if i == 2 || i == 4 {
            p.text(
                egui::pos2(x + cw / 2.0, rect.center().y),
                Align2::CENTER_CENTER,
                ":",
                FontId::proportional(height * 0.62),
                th.text_dim,
            );
            x += cw + gap;
        }
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(dw, height));
        p.rect_filled(r, CornerRadius::same(8), th.panel);
        p.rect_stroke(
            r,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, th.line),
            egui::StrokeKind::Inside,
        );
        // 翻页卡中间那道折线
        p.line_segment(
            [
                egui::pos2(r.left() + 2.0, r.center().y),
                egui::pos2(r.right() - 2.0, r.center().y),
            ],
            Stroke::new(1.0_f32, util::alpha(th.text_weak, 60)),
        );
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            ch.to_string(),
            FontId::proportional(height * 0.60),
            th.text,
        );
        x += dw + gap;
    }
}

/// 发光样式：深底 + 叠几层半透明字冒充光晕
fn draw_glow(ui: &mut Ui, th: &Theme, hms: &[char]) {
    let height = 104.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    let inset = rect.shrink2(Vec2::new(0.0, 4.0));
    // 不管外面是浅纸还是深底，发光面板都压成深色，字才亮得起来
    let glow_bg = util::mix(th.bg, Color32::from_rgb(10, 12, 14), 0.9);
    p.rect_filled(inset, CornerRadius::same(10), glow_bg);

    let text: String = hms.iter().collect::<String>();
    // 12:34:56 → 每两位插一个冒号
    let text = format!(
        "{}:{}:{}",
        &text[0..2],
        &text[2..4],
        &text[4..6]
    );
    let size = inset.height() * 0.72;
    let c = inset.center();
    let font = FontId::proportional(size);
    let ink = util::mix(th.primary, Color32::WHITE, 0.74);
    let halo = util::alpha(ink, 16);
    let halo2 = util::alpha(ink, 34);
    for (dx, dy) in [
        (-4.0, 0.0),
        (4.0, 0.0),
        (0.0, -4.0),
        (0.0, 4.0),
        (-3.0, -3.0),
        (3.0, -3.0),
        (-3.0, 3.0),
        (3.0, 3.0),
    ] {
        p.text(
            rect.center() + egui::vec2(dx, dy),
            egui::Align2::CENTER_CENTER,
            text.as_str(),
            font.clone(),
            halo,
        );
    }
    for (dx, dy) in [(-1.6, 0.0), (1.6, 0.0), (0.0, -1.6), (0.0, 1.6)] {
        p.text(
            rect.center() + egui::vec2(dx, dy),
            egui::Align2::CENTER_CENTER,
            text.as_str(),
            font.clone(),
            halo2,
        );
    }
    // 中间那一层：同字号但压到几乎不透明，起过渡作用
    // 核心字画两遍，压住下面的光晕
    p.text(c, Align2::CENTER_CENTER, text.as_str(), font.clone(), ink);
    p.text(c, Align2::CENTER_CENTER, text.as_str(), font, ink);
}

/// 时钟卡。返回被点中的配色下标（换主题用）。
pub fn clock_card(
    ui: &mut Ui,
    th: &Theme,
    style: &mut ClockStyle,
    cur_palette: usize,
    hour_text: &str,
    fold: &mut bool,
) -> Option<usize> {
    let now = Local::now();
    let hms = chars_of(now.hour(), now.minute(), now.second());

    let mut clicked_palette = None;
    widgets::card(ui, th, |ui| {
        // 卡头：左边「本地时间 · 申时 壬申」，右边三种样式；窄屏样式换到下一行，
        // 折叠后只留这一行 + 小号读数，把屏幕让给日历/签筒
        let narrow = fulu_ui::narrow(ui);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("本地时间 · {}", hour_text))
                    .size(th.fs_small)
                    .color(th.text_weak),
            );
            if narrow {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if widgets::chip(ui, th, if *fold { "展开" } else { "收起" }, false).clicked() {
                        *fold = !*fold;
                    }
                    if *fold {
                        // 墨水屏一分钟才刷一次，别把秒摆出来装忙
                        let txt = if crate::eink::on() {
                            format!("{:02}:{:02}", now.hour(), now.minute())
                        } else {
                            format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
                        };
                        ui.label(
                            RichText::new(txt)
                                .size((th.fs_head * 0.86).max(15.0))
                                .monospace()
                                .color(th.text),
                        );
                    }
                });
            } else {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for st in ClockStyle::ALL.iter().rev() {
                        if widgets::chip(ui, th, st.label(), *style == *st).clicked() {
                            *style = *st;
                        }
                    }
                });
            }
        });
        if narrow && *fold {
            return;
        }
        if narrow {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for st in ClockStyle::ALL.iter() {
                    if widgets::chip(ui, th, st.label(), *style == *st).clicked() {
                        *style = *st;
                    }
                }
            });
        }
        ui.add_space(6.0);

        // 显示区居中
        ui.with_layout(Layout::top_down(Align::Center), |ui| match style {
            ClockStyle::Digital => draw_digital(ui, th, &hms),
            ClockStyle::Flip => draw_flip(ui, th, &hms),
            ClockStyle::Glow => {
                ui.set_width(ui.available_width());
                draw_glow(ui, th, &hms)
            }
        });

        ui.add_space(8.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            if let Some(i) = widgets::palette_dots(ui, th, cur_palette) {
                clicked_palette = Some(i);
            }
        });
    });
    clicked_palette
}

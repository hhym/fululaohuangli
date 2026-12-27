//! 绘制基元：卡片、胶囊、色点、分栏标题、键值行、分隔线。
//!
//! 全部以 `&Theme` 取色，不写死颜色；换配色只需换 `Theme`。

use egui::{
    Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::palette::{self, PALETTES};
use crate::theme::Theme;
use crate::util;

/// 卡片。圆角 + 1px 描边 + 内边距，闭包里正常写 `ui.xxx()`。
pub fn card<R>(ui: &mut Ui, th: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(th.card)
        .stroke(Stroke::new(1.0_f32, th.line))
        .corner_radius(CornerRadius::same(th.radius as u8))
        .inner_margin(Margin::same(16))
        .show(ui, add)
        .inner
}

/// 卡片里的淡底块（宜忌、签文这种需要压一层底的）。
pub fn panel<R>(ui: &mut Ui, th: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(th.panel)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, add)
        .inner
}

/// 主色淡底块，突出「当前这条」。
pub fn highlight<R>(ui: &mut Ui, th: &Theme, alpha: u8, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(th.tint(alpha))
        .stroke(Stroke::new(1.0_f32, th.glow_line()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, add)
        .inner
}

/// 分栏小标题，前面带一根点缀色竖线。
pub fn section(ui: &mut Ui, th: &Theme, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 13.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(2), th.accent);
        ui.add_space(6.0);
        ui.label(RichText::new(text).size(th.fs_small).color(th.text_dim).strong());
    });
}

/// 胶囊按钮。`on` 为真时用主色淡底。
pub fn chip(ui: &mut Ui, th: &Theme, text: &str, on: bool) -> Response {
    let fill = if on { th.chip_on } else { Color32::TRANSPARENT };
    let stroke = if on {
        Stroke::new(1.0_f32, util::alpha(th.primary, 120))
    } else {
        Stroke::new(1.0_f32, th.line)
    };
    let color = if on { th.primary } else { th.text_dim };
    let r = Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            // 胶囊里的字不许折行：换行布局时被挤窄也不能变成两行
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.label(RichText::new(text).size(th.fs_small).color(color));
        })
        .response;
    r.interact(Sense::click())
}

/// 一排配色色点，点击返回被点的下标。
pub fn palette_dots(ui: &mut Ui, th: &Theme, current: usize) -> Option<usize> {
    let mut hit = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        for (i, p) in PALETTES.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            let c = rect.center();
            let ring = if i == current {
                Stroke::new(2.0_f32, th.text)
            } else {
                Stroke::new(1.0_f32, th.line)
            };
            ui.painter().circle_filled(c, 7.0, p.primary);
            ui.painter().circle_stroke(c, 7.0, ring);
            if resp.hovered() {
                ui.painter().circle_stroke(c, 9.5, Stroke::new(1.0_f32, th.accent));
                resp.clone().on_hover_text(format!("{} · {}", p.name, p.id));
            }
            if resp.clicked() {
                hit = Some(i);
            }
        }
    });
    hit
}

/// 键值行：键灰值亮，值紧跟在键后面。
pub fn kv(ui: &mut Ui, th: &Theme, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(th.fs_small).color(th.text_weak));
        ui.add_space(2.0);
        ui.label(RichText::new(value).size(th.fs_small).color(th.text_dim));
    });
}

/// 键值行（值靠右），适合卡片宽、一栏一值。
pub fn kv_right(ui: &mut Ui, th: &Theme, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(th.fs_small).color(th.text_weak));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(th.fs_small).color(th.text));
        });
    });
}

/// 一条细线。
pub fn divider(ui: &mut Ui, th: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, th.line);
}

/// 主标题 + 说明，卡头用。
pub fn headline(ui: &mut Ui, th: &Theme, title: &str, sub: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(th.fs_head).color(th.text).strong());
        if !sub.is_empty() {
            ui.label(RichText::new(sub).size(th.fs_small).color(th.text_weak));
        }
    });
}

/// 大号数字（时钟/计数），用主色画。
pub fn mega(ui: &mut Ui, th: &Theme, text: &str, size: f32) -> Response {
    ui.label(
        RichText::new(text)
            .size(size)
            .color(th.primary)
            .font(FontId::proportional(size)),
    )
}

/// 一句提示文字。
pub fn hint(ui: &mut Ui, th: &Theme, text: &str) {
    ui.label(RichText::new(text).size(th.fs_small).color(th.text_weak));
}

/// 主色实心小徽标，签号/档位用。
pub fn badge(ui: &mut Ui, th: &Theme, text: &str) {
    Frame::new()
        .fill(util::alpha(th.primary, 210))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(util::readable(th.card, th.primary)));
        });
}

/// 配色名 → 下标，快捷给调用方用。
pub fn palette_index(name: &str) -> Option<usize> {
    palette::index_of(name)
}

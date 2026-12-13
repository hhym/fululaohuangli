//! 配色与背景（与福禄天气同一套视觉基调）

use egui::{Color32, CornerRadius, Rect, Shape, Stroke, StrokeKind, Painter};

pub const TXT: Color32 = Color32::from_rgb(233, 240, 255);
pub const MUTED: Color32 = Color32::from_rgb(160, 176, 210);
pub const DIM: Color32 = Color32::from_rgb(120, 138, 175);
pub const ACCENT: Color32 = Color32::from_rgb(88, 210, 255);
pub const WARM: Color32 = Color32::from_rgb(255, 209, 102);
/// 老黄历：宜
pub const GOOD: Color32 = Color32::from_rgb(122, 219, 155);
/// 老黄历：忌
pub const BAD: Color32 = Color32::from_rgb(255, 138, 128);

pub const BG_TOP: Color32 = Color32::from_rgb(9, 17, 40);

pub fn card_bg() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, 12)
}

pub fn card_stroke() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, 38)
}

pub fn background(painter: &Painter, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), Color32::from_rgb(9, 17, 40));
    mesh.colored_vertex(rect.right_top(), Color32::from_rgb(13, 24, 54));
    mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(22, 34, 74));
    mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(16, 27, 62));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub fn card(painter: &Painter, rect: Rect, radius: u8) {
    painter.rect_filled(rect, CornerRadius::same(radius), card_bg());
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, card_stroke()),
        StrokeKind::Inside,
    );
}

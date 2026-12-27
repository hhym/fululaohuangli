//! 签筒视图：签号、签本、古人、签诗、圣意、解曰。
//!
//! 数据来自 hhym/qiantong（`signs.rs`），只有「圣意」「解曰」两段正文，
//! 所以不硬造「卦象」「又曰」，改成宫位/吉凶/古人一行小字。

use egui::{Align, Layout, RichText, Ui};

use fulu_ui::prelude::*;

use crate::signs::{Deck, Sign};

/// 签的正身。`cap` 是外部量好的可用宽度：签诗块必须按它收边，
/// 否则内部算出的 `available_width` 会被撑大的父级带跑、整块溢出右边。
pub fn sign_view(ui: &mut Ui, th: &Theme, deck: &Deck, s: &Sign, cap: f32) {
    // 签号 + 吉凶
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("第 {} 签", s.no))
                .size(th.fs_title + 4.0)
                .color(th.text)
                .strong(),
        );
        ui.add_space(6.0);
        if !s.grade.trim().is_empty() {
            widgets::badge(ui, th, s.grade);
        }
        // 有的签谱本来就不标宫位/吉凶（如妙峰山圣母本），空着就别硬画分隔点
        let meta = [s.palace.trim(), s.grade.trim()]
            .iter()
            .filter(|v| !v.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ");
        if !meta.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(meta).size(th.fs_small).color(th.text_weak));
            });
        }
    });
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(
            RichText::new(format!("{}　·　古人：{}", deck.name, s.ancient))
                .size(th.fs_small)
                .color(th.text_dim),
        )
        .wrap(),
    );
    ui.add_space(6.0);

    // 签诗：居中的橙色块
    let mut lines: Vec<&str> = s.poem.split('\n').filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        lines.push("（此签原谱未收签诗）");
    }
    // 签诗块：自己定框、自己画字，居中不靠布局猜
    let body = th.fs_body + 2.0;
    let line_h = body * 1.55;
    let pad = 12.0;
    let w = ui.available_width().min(cap).max(120.0);
    let h = pad * 2.0 + lines.len() as f32 * line_h - (line_h - body);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::CornerRadius::same(10), th.tint(38));
    p.rect_stroke(
        rect,
        egui::CornerRadius::same(10),
        egui::Stroke::new(1.0_f32, th.glow_line()),
        egui::StrokeKind::Inside,
    );
    for (k, l) in lines.iter().enumerate() {
        p.text(
            egui::pos2(rect.center().x, rect.top() + pad + k as f32 * line_h),
            egui::Align2::CENTER_TOP,
            *l,
            egui::FontId::proportional(body),
            th.primary,
        );
    }
    ui.add_space(8.0);

    if !s.shengyi.trim().is_empty() {
        section_text(ui, th, "圣意", s.shengyi);
    }
    if !s.jieyue.trim().is_empty() {
        section_text(ui, th, "解曰", s.jieyue);
    }
    ui.add_space(2.0);
    widgets::hint(
        ui,
        th,
        "签文截取自 hhym/qiantong 民间灵签合辑，全文见仓库；解签以原谱为准。",
    );
}

fn section_text(ui: &mut Ui, th: &Theme, title: &str, body: &str) {
    widgets::section(ui, th, title);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.add(
            egui::Label::new(RichText::new(body).size(th.fs_small).color(th.text_dim))
                .wrap(),
        );
    });
    ui.add_space(4.0);
}

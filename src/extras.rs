//! 备选信息条：未来七日、当月节气
//!
//! 这两块数据与「日历视图当天」绑定，算一次就好；每帧重算会把界面拖慢
//! （每项都要构造一次 Lunar），所以拆成「先取数据、再画」。

use chrono::{Datelike, NaiveDate};
use egui::{Align2, Color32, CornerRadius, FontId, Sense, pos2, vec2};
use lunar_rust::lunar::LunarRefHelper;
use lunar_rust::solar::{self, SolarRefHelper};

use crate::lunar;
use crate::theme::{ACCENT, DIM, MUTED, TXT, WARM};

/// 七日条里的一格
#[derive(Clone, Debug)]
pub struct WeekItem {
    pub day: u32,
    pub month: u32,
    pub lunar: String,
    pub day_gz: String,
    pub tag: String,
}

/// 从 base 开始连续 7 天的阳历/农历/干支/节日节气
pub fn week_items(base: NaiveDate) -> Vec<WeekItem> {
    (0..7)
        .map(|i| {
            let d = base + chrono::Duration::days(i);
            let l = lunar::of(d);
            WeekItem {
                day: d.day(),
                month: d.month(),
                lunar: l.lunar,
                day_gz: l.day_gz,
                tag: l.tag,
            }
        })
        .collect()
}

pub fn week_strip(ui: &mut egui::Ui, items: &[WeekItem]) {
    let avail = ui.available_width();
    let cw = ((avail - 6.0 * 6.0) / 7.0).floor().clamp(56.0, 96.0);
    let ch = 78.0;
    let total = cw * 7.0 + 6.0 * 6.0;
    ui.horizontal(|ui| {
        ui.add_space(((avail - total) * 0.5).max(0.0));
        for (i, it) in items.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(vec2(cw, ch), Sense::hover());
            let p = ui.painter();
            p.rect_filled(
                rect.shrink(2.0),
                CornerRadius::same(10),
                Color32::from_rgba_unmultiplied(255, 255, 255, if i == 0 { 22 } else { 10 }),
            );
            let cx = rect.center().x;
            p.text(
                pos2(cx, rect.top() + 9.0),
                Align2::CENTER_TOP,
                if i == 0 {
                    "今天".to_string()
                } else {
                    format!("{}/{}", it.month, it.day)
                },
                FontId::proportional(12.0),
                if i == 0 { ACCENT } else { TXT },
            );
            p.text(
                pos2(cx, rect.top() + 31.0),
                Align2::CENTER_TOP,
                &it.lunar,
                FontId::proportional(10.5),
                MUTED,
            );
            p.text(
                pos2(cx, rect.top() + 48.0),
                Align2::CENTER_TOP,
                &it.day_gz,
                FontId::proportional(11.5),
                ACCENT,
            );
            if !it.tag.is_empty() {
                p.text(
                    pos2(cx, rect.top() + 64.0),
                    Align2::CENTER_TOP,
                    &it.tag,
                    FontId::proportional(9.5),
                    WARM,
                );
            }
        }
    });
}

/// 当月节气：把「12月7日 大雪」拼成一行
pub fn month_jieqi_items(year: i32, month: u32) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    for d in 1..=31u32 {
        let Some(date) = NaiveDate::from_ymd_opt(year, month, d) else {
            break;
        };
        let jq = solar::from_ymd(
            date.year() as i64,
            date.month() as i64,
            date.day() as i64,
        )
        .get_lunar()
        .get_jie_qi();
        if !jq.is_empty() {
            items.push(format!("{}月{}日 {}", month, d, jq));
        }
    }
    items
}

pub fn month_jieqi(ui: &mut egui::Ui, items: &[String]) {
    if items.is_empty() {
        return;
    }
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("本月节气").size(10.5).color(DIM));
        ui.label(
            egui::RichText::new(items.join("　·　"))
                .size(10.5)
                .color(MUTED),
        );
    });
}

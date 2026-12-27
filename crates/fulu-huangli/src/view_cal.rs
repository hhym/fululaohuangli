//! 日历卡：年历 / 月历 / 日历 三种视图 + 七日条。
//!
//! 版式照 0.5.6 的观感排：日期胶囊 → 巨型红字日期（两侧干支竖排）→ 彭祖百忌 →
//! 宜/忌 → 纳音值神一行 → 暗红农历横幅 → 七日条 → 本月节气。

use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, Ui, Vec2};

use fulu_ui::prelude::*;

use crate::almanac::{self, AlmanacDay, DayBrief, Luck};

/// 通书里的朱红：宜、忌、凶日、农历横幅都用它，深浅主题下都压得住
pub const ZHU: Color32 = Color32::from_rgb(0xB0, 0x3A, 0x2E);
/// 朱红的深一档，做横幅底
pub const ZHU_DEEP: Color32 = Color32::from_rgb(0x8E, 0x2C, 0x24);

fn txt(
    p: &egui::Painter,
    x: f32,
    y: f32,
    text: &str,
    size: f32,
    color: Color32,
    anchor: Align2,
) {
    p.text(
        egui::pos2(x, y),
        anchor,
        text,
        FontId::proportional(size),
        color,
    );
}

/// 竖排文字，返回占用宽度
fn vertical(p: &egui::Painter, x: f32, y0: f32, text: &str, size: f32, color: Color32) -> f32 {
    for (i, ch) in text.chars().enumerate() {
        txt(
            p,
            x,
            y0 + i as f32 * (size + 3.0),
            &ch.to_string(),
            size,
            color,
            Align2::CENTER_TOP,
        );
    }
    size
}

/// 日历页里需要外面处理的两个动作
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayClick {
    Prev,
    Next,
}

/// 日历视图（0.5.6 的「日历」tab）
pub fn day_view(ui: &mut Ui, th: &Theme, d: &AlmanacDay) -> Option<DayClick> {
    let mut click = None;

    // 顶部日期胶囊
    ui.vertical_centered(|ui| {
        egui::Frame::new()
            .fill(th.panel)
            .stroke(Stroke::new(1.0_f32, th.line))
            .corner_radius(CornerRadius::same(11))
            .inner_margin(egui::Margin::symmetric(16, 4))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{}  {}", d.solar_full, d.weekday))
                        .size(th.fs_body)
                        .color(th.text),
                );
            });
    });
    ui.add_space(6.0);

    // ── 巨型日期 + 两侧竖排干支
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 118.0),
        Sense::click(),
    );
    let p = ui.painter();
    let cx = rect.center().x;
    let band = rect.center().y;

    // 左：年柱 + 月柱
    let lx = rect.left() + 74.0;
    vertical(p, lx, band - 44.0, &format!("{}年", d.year_ganzhi), 15.0, th.text_dim);
    vertical(p, lx + 24.0, band - 44.0, &format!("{}月", d.month_ganzhi), 15.0, th.text_dim);

    // 右：日柱 + 黄黑道
    let rx = rect.right() - 74.0;
    vertical(p, rx - 24.0, band - 44.0, &format!("{}日", d.day_ganzhi), 15.0, th.text_dim);
    let dao = if d.huangdao { "黄道吉日" } else { "黑道凶日" };
    let mut dy = band - 44.0;
    for ch in dao.chars().enumerate() {
        let color = if ch.0 == 2 || ch.0 == 3 { ZHU } else { th.text_weak };
        txt(
            p,
            rx,
            dy,
            &ch.1.to_string(),
            13.0,
            color,
            Align2::CENTER_TOP,
        );
        dy += 16.0;
    }

    // 中：‹ 26 ›
    txt(p, cx, band, &d.big_day, 96.0, ZHU, Align2::CENTER_CENTER);
    let btn = 17.0;
    for (ax, dir) in [(cx - 118.0, DayClick::Prev), (cx + 118.0, DayClick::Next)] {
        let c = egui::pos2(ax, band);
        p.circle_stroke(c, btn, Stroke::new(1.2_f32, util::alpha(th.text_dim, 120)));
        let gl = if dir == DayClick::Prev { "‹" } else { "›" };
        txt(p, ax, band, gl, 20.0, th.text_dim, Align2::CENTER_CENTER);
        let hit = egui::Rect::from_center_size(c, Vec2::splat(btn * 2.0));
        if ui
            .interact(hit, ui.id().with(("daynav", dir == DayClick::Prev)), Sense::click())
            .clicked()
        {
            click = Some(dir);
        }
    }

    ui.add_space(2.0);

    // 彭祖百忌
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(format!("彭祖百忌　{}", d.pengzu))
                .size(th.fs_small)
                .color(th.text_weak),
        );
    });
    ui.add_space(4.0);

    // 宜 / 忌
    yi_ji(ui, th, "宜", d.yi);
    yi_ji(ui, th, "忌", d.ji);
    ui.add_space(4.0);

    // 纳音 / 值神 / 建除 / 星宿
    let zhishen = format!(
        "{}({})",
        d.zhishen,
        if d.huangdao { "吉" } else { "凶" }
    );
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(format!(
                "纳音 {}　值神 {}　建除 {}　星宿 {}",
                d.nayin, zhishen, d.jianchu, d.xingxiu
            ))
            .size(th.fs_small)
            .color(th.text_dim),
        );
        ui.label(
            RichText::new(&d.chong_sha)
                .size(th.fs_small)
                .color(th.text_dim),
        );
        ui.label(
            RichText::new(&d.shensha)
                .size(th.fs_small)
                .color(th.text_weak),
        );
    });
    ui.add_space(8.0);

    // ── 暗红农历横幅
    banner(ui, th, d);
    ui.add_space(8.0);

    click
}

fn yi_ji(ui: &mut Ui, th: &Theme, label: &str, items: &[&str]) {
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(RichText::new(label).size(th.fs_head).color(ZHU).strong());
        ui.add_space(4.0);
        let text = items.join("　");
        ui.add(
            egui::Label::new(RichText::new(text).size(th.fs_small).color(th.text))
                .wrap(),
        );
    });
}

/// 农历横幅：左农历年月+大字日、中生肖圆牌、右星期
fn banner(ui: &mut Ui, _th: &Theme, d: &AlmanacDay) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 76.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), ZHU_DEEP);

    let ink = Color32::from_rgb(0xF6, 0xEF, 0xE6);
    let ink_dim = util::alpha(ink, 190);

    txt(
        p,
        rect.left() + 20.0,
        rect.top() + 15.0,
        &format!("农历{}年{}", d.lunar_year_text, d.lunar_month_text),
        12.0,
        ink_dim,
        Align2::LEFT_TOP,
    );
    txt(
        p,
        rect.left() + 20.0,
        rect.top() + 32.0,
        &d.lunar_day_text,
        27.0,
        ink,
        Align2::LEFT_TOP,
    );

    // 生肖圆牌（白圈 + 白字）
    let c = egui::pos2(rect.center().x, rect.center().y - 6.0);
    p.circle_filled(c, 21.0, util::alpha(ink, 28));
    p.circle_stroke(c, 21.0, Stroke::new(1.5_f32, util::alpha(ink, 200)));
    txt(p, c.x, c.y, d.chong_zodiac, 20.0, ink, Align2::CENTER_CENTER);
    txt(
        p,
        c.x,
        c.y + 24.0,
        &format!("冲{}", d.chong_zodiac),
        11.0,
        ink_dim,
        Align2::CENTER_TOP,
    );

    txt(
        p,
        rect.right() - 20.0,
        rect.center().y + 2.0,
        &d.weekday,
        17.0,
        ink,
        Align2::RIGHT_CENTER,
    );
}

/// 七日条：今天 + 往后六天，点一格跳那天
pub fn strip(ui: &mut Ui, th: &Theme, days: &[DayBrief], today: NaiveDate) -> Option<NaiveDate> {
    let mut hit = None;
    let n = days.len().max(1) as f32;
    let gap = 6.0;
    let w = (ui.available_width() - gap * (n - 1.0)) / n;
    let h = 52.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for d in days {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
            let is_today = d.date == today;
            let p = ui.painter();
            p.rect_filled(
                rect,
                CornerRadius::same(8),
                if is_today { th.tint(46) } else { th.panel },
            );
            if is_today {
                p.rect_stroke(
                    rect,
                    CornerRadius::same(8),
                    Stroke::new(1.2_f32, th.primary),
                    egui::StrokeKind::Inside,
                );
            }
            let cx = rect.center().x;
            let top = match d.term {
                Some(t) => t.to_string(),
                None => {
                    if is_today {
                        "今天".to_string()
                    } else {
                        format!("{}/{}", d.month, d.day)
                    }
                }
            };
            let top_color = if d.term.is_some() { ZHU } else { th.text_dim };
            txt(p, cx, rect.top() + 6.0, &top, 11.5, top_color, Align2::CENTER_TOP);
            txt(p, cx, rect.top() + 22.0, &d.lunar, 11.5, th.text_dim, Align2::CENTER_TOP);
            txt(p, cx, rect.top() + 36.0, &d.ganzhi, 11.0, th.text_weak, Align2::CENTER_TOP);
            if resp.clicked() {
                hit = Some(d.date);
            }
        }
    });
    hit
}

/// 月历视图：7 列格阵，点格子回到日历
pub fn month_view(
    ui: &mut Ui,
    th: &Theme,
    year: i32,
    month: u32,
    selected: NaiveDate,
    today: NaiveDate,
) -> Option<NaiveDate> {
    let mut hit = None;
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let lead = first.weekday().num_days_from_monday() as usize;
    let dim = almanac::days_in_month(year, month);
    let rows = (lead + dim as usize + 6) / 7;

    // 列间距留 6px：格子各自成块，七列一眼能数清。
    // 窄屏（360 逻辑点）放不下 44 的格子，间距和字号都得缩，否则七列横着溢出。
    let narrow = ui.available_width() < 470.0;
    let gap = if narrow { 4.0 } else { 6.0 };
    let cell_w = ((ui.available_width() - gap * 6.0) / 7.0)
        .floor()
        .max(if narrow { 0.0 } else { 44.0 });
    let cell_h = if narrow { 46.0 } else { 52.0 };
    let pad = if narrow { 4.0 } else { 6.0 };
    let day_sz = if narrow { 12.0 } else { 13.0 };
    let small_sz = if narrow { 9.0 } else { 10.5 };
    let head_w = ["一", "二", "三", "四", "五", "六", "日"];

    // 整块自己排：一张画布上按行列算坐标，列宽绝对一致，谁也挤不歪
    let total_w = cell_w * 7.0 + gap * 6.0;
    let head_h = 22.0;
    let total_h = head_h + rows as f32 * cell_h + (rows as f32 - 1.0) * gap;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::click());
    let p = ui.painter();

    for (col, w) in head_w.iter().enumerate() {
        txt(
            p,
            rect.left() + col as f32 * (cell_w + gap) + cell_w * 0.5,
            rect.top() + head_h * 0.5,
            w,
            12.0,
            th.text_weak,
            Align2::CENTER_CENTER,
        );
    }

    for idx in 0..rows * 7 {
        let (row, col) = (idx / 7, idx % 7);
        let cell = egui::Rect::from_min_size(
            egui::pos2(
                rect.left() + col as f32 * (cell_w + gap),
                rect.top() + head_h + row as f32 * (cell_h + gap),
            ),
            Vec2::new(cell_w, cell_h),
        );
        if idx < lead || idx >= lead + dim as usize {
            continue;
        }
        let day_no = (idx - lead + 1) as u32;
        let Some(date) = NaiveDate::from_ymd_opt(year, month, day_no) else {
            continue;
        };
        let brief = almanac::brief(date);
        p.rect_filled(
            cell,
            CornerRadius::same(7),
            if date == selected {
                th.tint(60)
            } else {
                util::alpha(th.primary, 9)
            },
        );
        if date == today {
            p.rect_stroke(
                cell,
                CornerRadius::same(7),
                Stroke::new(1.2_f32, th.primary),
                egui::StrokeKind::Inside,
            );
        }
        txt(
            p,
            cell.left() + pad,
            cell.top() + pad * 0.8,
            &day_no.to_string(),
            day_sz,
            th.text,
            Align2::LEFT_TOP,
        );
        let small = match brief.term {
            Some(t) => t.to_string(),
            None => brief
                .lunar
                .chars()
                .skip_while(|c| *c != '月')
                .skip(1)
                .collect::<String>(),
        };
        if narrow {
            // 窄屏格子只有 38 宽：农历/节气挪到第二行左边，别和日号抢地方
            txt(
                p,
                cell.left() + pad,
                cell.top() + pad + 14.0,
                &small,
                small_sz,
                if brief.term.is_some() { ZHU } else { th.text_weak },
                Align2::LEFT_TOP,
            );
        } else {
            txt(
                p,
                cell.right() - pad,
                cell.top() + pad,
                &small,
                small_sz,
                if brief.term.is_some() { ZHU } else { th.text_weak },
                Align2::RIGHT_TOP,
            );
        }
        txt(
            p,
            cell.left() + pad,
            cell.bottom() - pad,
            &brief.ganzhi,
            small_sz,
            th.text_weak,
            Align2::LEFT_BOTTOM,
        );
        if let Some(pos) = resp.interact_pointer_pos() {
            if resp.clicked() && cell.contains(pos) {
                hit = Some(date);
            }
        }
    }
    hit
}

/// 年历视图：12 个月块，点一块跳到该月月历
pub fn year_view(ui: &mut Ui, th: &Theme, year: i32) -> Option<(i32, u32)> {
    let mut hit = None;
    // 窄屏（360 逻辑点）：格子窄一半，月建去掉「月」字、节气只留名目，
    // 不然「1月」会和「庚子月」叠在一起、节气日期横着跑出卡片。
    let narrow = ui.available_width() < 470.0;
    let gap = if narrow { 6.0 } else { 8.0 };
    let w = ((ui.available_width() - gap * 3.0) / 4.0)
        .floor()
        .max(if narrow { 0.0 } else { 120.0 });
    let card_h = if narrow { 70.0 } else { 74.0 };
    for row in 0..3 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for col in 0..4 {
                let m = (row * 4 + col + 1) as u32;
                let Some(first) = NaiveDate::from_ymd_opt(year, m, 1) else {
                    continue;
                };
                let mid = NaiveDate::from_ymd_opt(year, m, 15).unwrap_or(first);
                let dm = almanac::for_date(mid);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, card_h), Sense::click());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::same(9), th.panel);
                p.rect_stroke(
                    rect,
                    CornerRadius::same(9),
                    Stroke::new(1.0_f32, th.line),
                    egui::StrokeKind::Inside,
                );
                let terms = almanac::terms_in_month(year, m);
                if narrow {
                    txt(
                        p,
                        rect.left() + 8.0,
                        rect.top() + 6.0,
                        &format!("{}月", m),
                        14.0,
                        th.text,
                        Align2::LEFT_TOP,
                    );
                    txt(
                        p,
                        rect.right() - 8.0,
                        rect.top() + 8.0,
                        &dm.month_ganzhi,
                        10.5,
                        th.primary,
                        Align2::RIGHT_TOP,
                    );
                    txt(
                        p,
                        rect.left() + 8.0,
                        rect.top() + 28.0,
                        &format!("农历{}", dm.lunar_month_short),
                        10.0,
                        th.text_dim,
                        Align2::LEFT_TOP,
                    );
                    let names = terms
                        .iter()
                        .map(|(_, n)| *n)
                        .collect::<Vec<_>>()
                        .join("·");
                    txt(
                        p,
                        rect.left() + 8.0,
                        rect.bottom() - 7.0,
                        &names,
                        9.0,
                        if terms.is_empty() { th.text_weak } else { ZHU },
                        Align2::LEFT_BOTTOM,
                    );
                } else {
                    txt(
                        p,
                        rect.left() + 10.0,
                        rect.top() + 8.0,
                        &format!("{}月", m),
                        15.0,
                        th.text,
                        Align2::LEFT_TOP,
                    );
                    txt(
                        p,
                        rect.right() - 10.0,
                        rect.top() + 10.0,
                        &format!("{}月", dm.month_ganzhi),
                        12.0,
                        th.primary,
                        Align2::RIGHT_TOP,
                    );
                    txt(
                        p,
                        rect.left() + 10.0,
                        rect.top() + 32.0,
                        &format!("农历{}", dm.lunar_month_short),
                        11.5,
                        th.text_dim,
                        Align2::LEFT_TOP,
                    );
                    let line = terms
                        .iter()
                        .map(|(d, n)| format!("{}日{}", d, n))
                        .collect::<Vec<_>>()
                        .join(" · ");
                    txt(
                        p,
                        rect.left() + 10.0,
                        rect.bottom() - 9.0,
                        &line,
                        10.5,
                        if terms.is_empty() { th.text_weak } else { ZHU },
                        Align2::LEFT_BOTTOM,
                    );
                }
                if resp.clicked() {
                    hit = Some((year, m));
                }
            }
        });
        ui.add_space(gap);
    }
    hit
}

/// 十二时辰小条（保留原来那张卡，信息密度高）
pub fn hours_row(ui: &mut Ui, th: &Theme, d: &AlmanacDay) {
    let now_idx = almanac::hour_index(Local::now().hour() as u32);
    let n = 12.0;
    let gap = 4.0;
    let w = (ui.available_width() - gap * (n - 1.0)) / n;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, h) in d.hours.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::click());
            let p = ui.painter();
            let on = i == now_idx;
            p.rect_filled(
                rect,
                CornerRadius::same(6),
                if on { th.tint(46) } else { th.panel },
            );
            let color = match h.level {
                Luck::Ji => th.primary,
                Luck::Ping => th.text_dim,
                Luck::Xiong => ZHU,
            };
            txt(p, rect.center().x, rect.top() + 5.0, &h.name, 12.0, color, Align2::CENTER_TOP);
            txt(
                p,
                rect.center().x,
                rect.top() + 21.0,
                h.span,
                9.5,
                th.text_weak,
                Align2::CENTER_TOP,
            );
            let tag = match h.level {
                Luck::Ji => "吉",
                Luck::Ping => "平",
                Luck::Xiong => "凶",
            };
            txt(
                p,
                rect.center().x,
                rect.bottom() - 5.0,
                tag,
                10.0,
                color,
                Align2::CENTER_BOTTOM,
            );
            resp.on_hover_text(format!("{} {}", h.name, h.span));
        }
    });
}

/// 未来若干天（今天起 n 天）的轻量数据
pub fn next_days(today: NaiveDate, n: i64) -> Vec<DayBrief> {
    (0..n).map(|i| almanac::brief(today + Duration::days(i))).collect()
}

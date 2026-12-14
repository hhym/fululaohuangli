//! 万年历：年历 / 月历 / 日历（含六十甲子干支）

use chrono::{Datelike, Local, NaiveDate};
use egui::{
    Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};
use lunar_rust::lunar::LunarRefHelper;
use lunar_rust::solar::{self, SolarRefHelper};

use crate::theme as th;

/* ---------- 六十甲子 ---------- */

pub const JIAZI: [&str; 60] = [
    "甲子", "乙丑", "丙寅", "丁卯", "戊辰", "己巳", "庚午", "辛未", "壬申", "癸酉", "甲戌", "乙亥",
    "丙子", "丁丑", "戊寅", "己卯", "庚辰", "辛巳", "壬午", "癸未", "甲申", "乙酉", "丙戌", "丁亥",
    "戊子", "己丑", "庚寅", "辛卯", "壬辰", "癸巳", "甲午", "乙未", "丙申", "丁酉", "戊戌", "己亥",
    "庚子", "辛丑", "壬寅", "癸卯", "甲辰", "乙巳", "丙午", "丁未", "戊申", "己酉", "庚戌", "辛亥",
    "壬子", "癸丑", "甲寅", "乙卯", "丙辰", "丁巳", "戊午", "己未", "庚申", "辛酉", "壬戌", "癸亥",
];

/// 干支 → 甲子序号（1..=60）
pub fn jiazi_no(gz: &str) -> Option<usize> {
    JIAZI.iter().position(|x| *x == gz).map(|i| i + 1)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Year,
    Month,
    Day,
}

#[derive(Clone)]
struct DayCell {
    date: NaiveDate,
    day: u32,
    sub: String,
    /// 0 普通农历日，1 节气，2 节日
    kind: u8,
    gz: String,
    first: bool,
}

#[derive(Clone)]
struct MonthBrief {
    month: u32,
    lunar: String,
    gz: String,
    jq: String,
}

pub struct CalState {
    pub open: bool,
    view: View,
    year: i32,
    month: u32,
    day: NaiveDate,
    month_cache: Option<(i32, u32, Vec<Option<DayCell>>)>,
    year_cache: Option<(i32, Vec<MonthBrief>)>,
}

impl Default for CalState {
    fn default() -> Self {
        let today = Local::now().date_naive();
        CalState {
            open: false,
            view: View::Month,
            year: today.year(),
            month: today.month(),
            day: today,
            month_cache: None,
            year_cache: None,
        }
    }
}

impl CalState {
    /// 调试/快捷入口：按名字打开某个视图
    pub fn open_with(&mut self, name: &str) {
        let today = Local::now().date_naive();
        self.open = true;
        self.goto(today);
        self.view = match name {
            "year" => View::Year,
            "day" => View::Day,
            _ => View::Month,
        };
    }

    fn goto(&mut self, date: NaiveDate) {
        self.year = date.year();
        self.month = date.month();
        self.day = date;
    }

    fn step(&mut self, delta: i32) {
        match self.view {
            View::Year => {
                self.year += delta;
                self.year_cache = None;
            }
            View::Month => {
                let mut y = self.year;
                let mut m = self.month as i32 + delta;
                while m < 1 {
                    m += 12;
                    y -= 1;
                }
                while m > 12 {
                    m -= 12;
                    y += 1;
                }
                self.year = y;
                self.month = m as u32;
                self.month_cache = None;
                if let Some(d) = NaiveDate::from_ymd_opt(y, self.month, 1) {
                    self.day = d;
                }
            }
            View::Day => {
                if let Some(d) = self.day.checked_add_signed(chrono::Duration::days(delta as i64)) {
                    self.goto(d);
                }
            }
        }
    }

    fn month_cells(&mut self) -> Vec<Option<DayCell>> {
        if let Some((y, m, v)) = &self.month_cache {
            if *y == self.year && *m == self.month {
                return v.clone();
            }
        }
        let v = build_month(self.year, self.month);
        self.month_cache = Some((self.year, self.month, v.clone()));
        v
    }

    fn year_months(&mut self) -> Vec<MonthBrief> {
        if let Some((y, v)) = &self.year_cache {
            if *y == self.year {
                return v.clone();
            }
        }
        let v = build_year(self.year);
        self.year_cache = Some((self.year, v.clone()));
        v
    }

    /* ---------- 界面 ---------- */

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.header_ui(ui, |_| {});
        self.sep(ui);
        self.body_ui(ui);
    }

    /// 顶栏：左「年历 / 月历 / 日历」，右「签到环 · 今天 · ‹ ›」
    /// `right` 会在「今天」左边再排一截控件（签筒开关用）
    pub fn header_ui(&mut self, ui: &mut egui::Ui, mut right: impl FnMut(&mut egui::Ui)) {
        // 手机竖屏：两排。上排视图切换 + 翻页/今天，下排签筒控件，避免挤成一团溢出
        if crate::narrow(ui) {
            ui.horizontal(|ui| {
                for (v, name) in [(View::Year, "年历"), (View::Month, "月历"), (View::Day, "日历")] {
                    if ui.selectable_label(self.view == v, name).clicked() {
                        self.view = v;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("》").clicked() {
                        self.step(1);
                    }
                    if ui.button("《").clicked() {
                        self.step(-1);
                    }
                    if ui.button("今天").clicked() {
                        self.open_today_keep_view();
                    }
                });
            });
            ui.add_space(4.0);
            // 必须套一层 horizontal，否则 right_to_left 会吃掉剩余整块高度、把控件摆到卡片中间
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    right(ui);
                });
            });
            return;
        }
        ui.horizontal(|ui| {
            for (v, name) in [(View::Year, "年历"), (View::Month, "月历"), (View::Day, "日历")] {
                if ui.selectable_label(self.view == v, name).clicked() {
                    self.view = v;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("›").clicked() {
                    self.step(1);
                }
                if ui.button("‹").clicked() {
                    self.step(-1);
                }
                if ui.button("今天").clicked() {
                    self.open_today_keep_view();
                }
                right(ui);
            });
        });
    }

    fn sep(&self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(6.0);
    }

    /// 视图主体（顶栏之下）
    pub fn body_ui(&mut self, ui: &mut egui::Ui) {
        match self.view {
            View::Year => self.year_ui(ui),
            View::Month => self.month_ui(ui),
            View::Day => self.day_ui(ui),
        }
    }

    /// 当前视图（供外部选择窗口尺寸）
    pub fn view_of(&self) -> View {
        self.view
    }

    fn open_today_keep_view(&mut self) {
        let today = Local::now().date_naive();
        self.goto(today);
        self.month_cache = None;
    }

    fn year_ui(&mut self, ui: &mut egui::Ui) {
        let months = self.year_months();
        let gz = lunar_year_gz(self.year);
        let huangdi = year_meta(self.year as i64);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("黄帝{}年  {}年  {}", huangdi, self.year, gz))
                    .size(16.0)
                    .color(th::txt()),
            );
        });
        ui.add_space(6.0);
        // 窄屏改 3 列：4 列时「丙午年 庚子月」会串到隔壁格子
        let cols = if crate::narrow(ui) { 3 } else { 4 };
        let cw = ((ui.available_width() - 24.0) / cols as f32)
            .floor()
            .clamp(58.0, 160.0);
        // 窄屏格子高一点，四行字才不叠在一起
        let ch = if crate::narrow(ui) {
            (cw * 0.80).clamp(70.0, 110.0)
        } else {
            (cw * 0.64).clamp(60.0, 100.0)
        };
        let mut pick: Option<u32> = None;
        for row in 0..(12 / cols) {
            ui.horizontal(|ui| {
                for col in 0..cols {
                    let idx = row * cols + col;
                    let m = &months[idx];
                    let (rect, resp) = ui.allocate_exact_size(vec2(cw, ch), Sense::click());
                    let p = ui.painter();
                    let bg = if resp.hovered() {
                        th::ink(26)
                    } else {
                        th::ink(10)
                    };
                    p.rect_filled(rect.shrink(3.0), CornerRadius::same(10), bg);
                    let cx = rect.center().x;
                    let nar = crate::narrow(ui);
                    p.text(
                        pos2(cx, rect.top() + ch * 0.10),
                        Align2::CENTER_TOP,
                        format!("{}月", m.month),
                        FontId::proportional(if nar { 15.5 } else { 17.0 }),
                        th::txt(),
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * 0.34),
                        Align2::CENTER_TOP,
                        &m.lunar,
                        FontId::proportional(if nar { 10.0 } else { 11.5 }),
                        th::muted(),
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * (if nar { 0.54 } else { 0.55 })),
                        Align2::CENTER_TOP,
                        &m.gz,
                        FontId::proportional(if nar { 9.5 } else { 10.5 }),
                        th::accent(),
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * (if nar { 0.76 } else { 0.74 })),
                        Align2::CENTER_TOP,
                        &m.jq,
                        FontId::proportional(if nar { 9.0 } else { 9.5 }),
                        th::dim(),
                    );
                    if resp.clicked() {
                        pick = Some(m.month);
                    }
                }
            });
            ui.add_space(2.0);
        }
        if let Some(m) = pick {
            self.month = m;
            self.month_cache = None;
            self.view = View::Month;
        }
    }

    fn month_ui(&mut self, ui: &mut egui::Ui) {
        let cells = self.month_cells();
        let today = Local::now().date_naive();
        let gz = lunar_month_gz(self.year, self.month);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("{}年{}月", self.year, self.month))
                    .size(16.0)
                    .color(th::txt()),
            );
            ui.label(egui::RichText::new(format!("　{}", gz)).size(12.0).color(th::muted()));
        });
        ui.add_space(6.0);

        let cw = ((ui.available_width() - 24.0) / 7.0).floor().clamp(32.0, 92.0);
        let ch = (cw * 0.64).clamp(40.0, 58.0);
        ui.horizontal(|ui| {
            for (i, w) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(vec2(cw, 20.0), Sense::hover());
                let col = if i >= 5 { th::bad() } else { th::good() };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    w,
                    FontId::proportional(11.0),
                    col,
                );
            }
        });

        let mut pick: Option<NaiveDate> = None;
        for chunk in cells.chunks(7) {
            ui.horizontal(|ui| {
                for slot in chunk {
                    match slot {
                        Some(c) => {
                            let sel = c.date == self.day;
                            let (rect, resp) = ui.allocate_exact_size(vec2(cw, ch), Sense::click());
                            draw_cell(ui, rect, resp.hovered(), sel, c, today);
                            if resp.clicked() {
                                pick = Some(c.date);
                            }
                        }
                        None => {
                            ui.allocate_exact_size(vec2(cw, ch), Sense::hover());
                        }
                    }
                }
            });
            ui.add_space(2.0);
        }
        if let Some(d) = pick {
            self.day = d;
            self.view = View::Day;
        }
    }

fn day_ui(&mut self, ui: &mut egui::Ui) {
        let d = self.day;
        let sol = solar::from_ymd(d.year() as i64, d.month() as i64, d.day() as i64);
        let lu = sol.get_lunar();
        const WK: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];

        let y_gz = lu.get_year_in_gan_zhi();
        let m_gz = lu.get_month_in_gan_zhi();
        let d_gz = lu.get_day_in_gan_zhi();
        let luck = lu.get_day_tian_shen_luck();
        let luck_txt = if luck == "吉" { "黄道吉日" } else { "黑道凶日" };
        let chong = lu.get_day_chong_sheng_xiao();
        let mut nav = 0i32;

        // 顶部日期胶囊：点一下回今天
        ui.vertical_centered(|ui| {
            let text = egui::RichText::new(format!("{}年{}月{}日", d.year(), d.month(), d.day()))
                .size(12.5)
                .color(th::txt());
            let btn = egui::Button::new(text)
                .fill(egui::Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, th::ink(48)))
                .corner_radius(CornerRadius::same(9))
                .min_size(vec2(190.0, 28.0));
            if ui.add(btn).on_hover_text("回到今天").clicked() {
                let today = Local::now().date_naive();
                self.goto(today);
            }
        });

        ui.add_space(2.0);

        // 超大日号 + 两侧竖排干支 + 左右翻页
        let nar = crate::narrow(ui);
        let hero_h = if nar { 78.0 } else { 92.0 };
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), hero_h), Sense::hover());
        let p = ui.painter().clone();
        let cy = rect.center().y;
        // 同位置错开 1.5px 再写一遍，凑出厚重的朱红大日
        for off in [0.0f32, 1.5] {
            p.text(
                pos2(rect.center().x + off, cy - 4.0),
                Align2::CENTER_CENTER,
                d.day().to_string(),
                FontId::proportional(if nar { 72.0 } else { 94.0 }),
                th::seal(),
            );
        }

        // 宽屏：干支竖排贴在日号两侧；窄屏：竖排会跟翻页钮打架，改成日号下方一行小字
        if !nar {
            let lh = 14.0;
            let lx = rect.left() + 20.0;
            let ly = cy - (lh * 8.0 + 10.0) * 0.5;
            let ly = vtext(&p, lx, ly, &format!("{}年", y_gz), 11.5, th::muted(), lh);
            vtext(&p, lx, ly + 10.0, &format!("{}月", m_gz), 11.5, th::muted(), lh);

            let rx = rect.right() - 20.0;
            let ry = cy - (lh * 7.0 + 10.0) * 0.5;
            let ry = vtext(&p, rx, ry, &format!("{}日", d_gz), 11.5, th::muted(), lh);
            vtext(&p, rx, ry + 10.0, luck_txt, 11.5, th::seal(), lh);
        }

        for (dir, id) in [(-1i32, "day-prev"), (1i32, "day-next")] {
            // 窄屏时把翻页圆钮贴到两侧，别压在日号上
            let off = if nar { rect.width() * 0.5 - 24.0 } else { 150.0 };
            let cx = rect.center().x + if dir < 0 { -off } else { off };
            let c = pos2(cx, cy);
            let r = 17.0;
            let resp = ui.interact(
                Rect::from_center_size(c, vec2(r * 2.0, r * 2.0)),
                ui.scope_id().with(id),
                Sense::click(),
            );
            p.circle_filled(c, r, if resp.hovered() { th::ink(34) } else { th::ink(14) });
            p.circle_stroke(c, r, Stroke::new(1.0, th::ink(52)));
            let s = -dir as f32;
            p.add(egui::Shape::line(
                vec![
                    pos2(c.x + 4.0 * s, c.y - 6.0),
                    pos2(c.x - 3.0 * s, c.y),
                    pos2(c.x + 4.0 * s, c.y + 6.0),
                ],
                Stroke::new(1.9, th::txt()),
            ));
            if resp.clicked() {
                nav = dir;
            }
        }

        if nar {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(egui::RichText::new(format!("{}年 {}月", y_gz, m_gz)).size(10.5).color(th::muted()));
                ui.label(egui::RichText::new("·").size(10.5).color(th::dim()));
                ui.label(egui::RichText::new(format!("{}日", d_gz)).size(10.5).color(th::muted()));
                ui.label(egui::RichText::new("·").size(10.5).color(th::dim()));
                ui.label(egui::RichText::new(luck_txt).size(10.5).color(th::seal()));
            });
            ui.add_space(4.0);
        }

        // 彭祖百忌
        let pengzu = format!("{}  {}", lu.get_peng_zu_gan(), lu.get_peng_zu_zhi());
        let (zr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        {
            let p = ui.painter();
            let cx = zr.center().x;
            p.text(
                pos2(cx, zr.top()),
                Align2::CENTER_TOP,
                "彭祖百忌",
                FontId::proportional(11.0),
                th::dim(),
            );
            p.text(
                pos2(cx, zr.top() + 15.0),
                Align2::CENTER_TOP,
                pengzu,
                FontId::proportional(13.0),
                th::muted(),
            );
        }

        // 宜 / 忌
        let yi = lu.get_day_yi(None).join(" ");
        let ji = lu.get_day_ji(None).join(" ");
        ui.add_space(10.0);
        egui::Frame::new()
            .fill(th::ink(7))
            .corner_radius(CornerRadius::same(9))
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                // 卡片/框自身左右内边距 12+12，减掉才不会顶出卡片
                let inner = (ui.available_width() - 24.0).max(120.0);
                ui.set_min_width(inner);
                for (tag, body, col) in [
                    ("宜", yi.as_str(), th::good()),
                    ("忌", ji.as_str(), th::bad()),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 9.0;
                        ui.label(egui::RichText::new(tag).size(14.0).strong().color(col));
                        ui.label(
                            egui::RichText::new(if body.is_empty() { "无" } else { body })
                                .size(13.0)
                                .color(th::txt()),
                        );
                    });
                    ui.add_space(2.0);
                }
            });

        // 细项
        let info1 = format!(
            "纳音 {}  值神 {}（{}）  建除 {}  星宿 {}",
            lu.get_day_na_yin(),
            lu.get_day_tian_shen(),
            luck,
            lu.get_zhi_xing(),
            lu.get_xiu()
        );
        let info2 = format!(
            "冲{}煞{}  财神{}  喜神{}  福神{}",
            lu.get_day_chong_desc(),
            lu.get_day_sha(),
            lu.get_day_position_cai_desc(),
            lu.get_day_position_xi_desc(),
            lu.get_day_position_fu_desc(None)
        );
        let jq = lu.get_jie_qi();
        let fes = lu.get_festivals().join("、");
        let mut extra = Vec::new();
        if !jq.is_empty() {
            extra.push(format!("节气 {}", jq));
        }
        if !fes.is_empty() {
            extra.push(fes);
        }
        let extra_txt = extra.join("  ");

        let mut h = 16.0 + 15.0 + 3.0 + 15.0;
        if !extra_txt.is_empty() {
            h += 4.0 + 16.0;
        }
        if nar {
            // 细项一行写不下，窄屏改成自动换行的小字
            ui.add_space(8.0);
            ui.label(egui::RichText::new(info1).size(11.0).color(th::dim()));
            ui.add_space(2.0);
            ui.label(egui::RichText::new(info2).size(11.0).color(th::dim()));
            if !extra_txt.is_empty() {
                ui.add_space(2.0);
                ui.label(egui::RichText::new(&extra_txt).size(11.5).color(th::warm()));
            }
            ui.add_space(6.0);
            let _ = h;
        } else {
        let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        {
            let p = ui.painter();
            let cx = tr.center().x;
            let mut y = tr.top();
            p.text(pos2(cx, y), Align2::CENTER_TOP, info1, FontId::proportional(11.0), th::dim());
            y += 15.0 + 3.0;
            p.text(pos2(cx, y), Align2::CENTER_TOP, info2, FontId::proportional(11.0), th::dim());
            y += 15.0 + 4.0;
            if !extra_txt.is_empty() {
                p.text(
                    pos2(cx, y),
                    Align2::CENTER_TOP,
                    extra_txt,
                    FontId::proportional(11.5),
                    th::warm(),
                );
            }
        }
        }

        // 底部横带：周末朱红、周一到周五松绿
        ui.add_space(8.0);
        let band = if is_weekend(d.weekday()) {
            th::seal()
        } else {
            th::moss()
        };
        let (br, _) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
        {
            let p = ui.painter();
            p.rect_filled(br, CornerRadius::same(10), band);
            p.text(
                pos2(br.left() + 16.0, br.top() + 12.0),
                Align2::LEFT_TOP,
                format!("农历{}年{}", cn_year(lu.get_year()), cn_month(lu.get_month())),
                FontId::proportional(10.5),
                th::cream_alpha(205),
            );
            p.text(
                pos2(br.left() + 16.0, br.bottom() - 32.0),
                Align2::LEFT_TOP,
                format!("{}日", lu.get_day_in_chinese()),
                FontId::proportional(20.0),
                th::cream(),
            );
            p.text(
                pos2(br.right() - 16.0, br.center().y),
                Align2::RIGHT_CENTER,
                WK[d.weekday().num_days_from_monday() as usize],
                FontId::proportional(17.0),
                th::cream(),
            );
            let bc = pos2(br.center().x, br.center().y);
            p.circle_filled(bc, 30.0, th::cream());
            p.text(
                pos2(bc.x, bc.y - 4.0),
                Align2::CENTER_CENTER,
                chong.clone(),
                FontId::proportional(21.0),
                band,
            );
            p.text(
                pos2(bc.x, bc.y + 15.0),
                Align2::CENTER_CENTER,
                format!("冲{}", chong),
                FontId::proportional(9.0),
                band,
            );
        }

        if nav != 0 {
            self.step(nav);
        }
    }

}

/* ---------- 单元绘制 ---------- */

fn draw_cell(ui: &egui::Ui, rect: Rect, hovered: bool, selected: bool, c: &DayCell, today: NaiveDate) {
    let p = ui.painter();
    let s = (rect.height() / 56.0).clamp(0.72, 1.05);
    let bg = if selected {
        th::accent_alpha(46)
    } else if hovered {
        th::ink(26)
    } else {
        th::ink(9)
    };
    p.rect_filled(rect.shrink(2.0), CornerRadius::same(8), bg);
    if selected {
        p.rect_stroke(
            rect.shrink(2.0),
            CornerRadius::same(8),
            Stroke::new(1.0, th::accent_alpha(150)),
            StrokeKind::Inside,
        );
    }
    let is_today = c.date == today;
    let num_color = if is_today {
        th::accent()
    } else if is_weekend(c.date.weekday()) {
        th::bad()
    } else {
        th::good()
    };
    p.text(
        pos2(rect.left() + 7.0 * s, rect.top() + 4.0 * s),
        Align2::LEFT_TOP,
        c.day.to_string(),
        FontId::proportional(15.0 * s),
        num_color,
    );
    let sub_color = match c.kind {
        1 => th::accent(),
        2 => th::warm(),
        _ => th::muted(),
    };
    p.text(
        pos2(rect.right() - 5.0 * s, rect.top() + 6.0 * s),
        Align2::RIGHT_TOP,
        &c.sub,
        FontId::proportional(10.5 * s),
        sub_color,
    );
    p.text(
        pos2(rect.left() + 7.0 * s, rect.bottom() - 6.0 * s),
        Align2::LEFT_BOTTOM,
        &c.gz,
        FontId::proportional(10.0 * s),
        th::dim(),
    );
    if c.first {
        p.circle_filled(pos2(rect.right() - 7.0 * s, rect.bottom() - 9.0 * s), 2.2 * s, th::warm());
    }
}

/* ---------- 数据构建 ---------- */

fn build_month(year: i32, month: u32) -> Vec<Option<DayCell>> {
    let first = match NaiveDate::from_ymd_opt(year, month, 1) {
        Some(d) => d,
        None => return Vec::new(),
    };
    let offset = first.weekday().num_days_from_monday() as usize;
    let mut out: Vec<Option<DayCell>> = vec![None; offset];
    let mut d = first;
    while d.month() == month {
        let sol = solar::from_ymd(d.year() as i64, d.month() as i64, d.day() as i64);
        let lu = sol.get_lunar();
        let jq = lu.get_jie_qi();
        let fes = lu.get_festivals().into_iter().next().unwrap_or_default();
        let lunar_day = lu.get_day_in_chinese();
        let (sub, kind) = if !jq.is_empty() {
            (jq.clone(), 1u8)
        } else if !fes.is_empty() {
            (fes.clone(), 2u8)
        } else {
            (lunar_day.clone(), 0u8)
        };
        out.push(Some(DayCell {
            date: d,
            day: d.day(),
            sub,
            kind,
            gz: lu.get_day_in_gan_zhi(),
            first: lunar_day == "初一",
        }));
        d = match d.succ_opt() {
            Some(n) => n,
            None => break,
        };
    }
    while out.len() % 7 != 0 {
        out.push(None);
    }
    out
}

fn build_year(year: i32) -> Vec<MonthBrief> {
    let mut list = Vec::with_capacity(12);
    for m in 1..=12u32 {
        let first = match NaiveDate::from_ymd_opt(year, m, 1) {
            Some(d) => d,
            None => continue,
        };
        let mut jq = Vec::new();
        let mut lunar = String::new();
        let mut gz = String::new();
        let mut d = first;
        while d.month() == m {
            let sol = solar::from_ymd(d.year() as i64, d.month() as i64, d.day() as i64);
            let lu = sol.get_lunar();
            let j = lu.get_jie_qi();
            if !j.is_empty() {
                jq.push(j);
            }
            if d.day() == 15 {
                lunar = format!("农历{}月", lu.get_month_in_chinese());
                gz = format!("{}月", lu.get_month_in_gan_zhi());
            }
            d = match d.succ_opt() {
                Some(n) => n,
                None => break,
            };
        }
        list.push(MonthBrief {
            month: m,
            lunar,
            gz,
            jq: jq.join(" · "),
        });
    }
    list
}

fn lunar_year_gz(year: i32) -> String {
    // 以农历正月初一附近的年份干支为准（立春前仍属上一年，这里取年中）
    let sol = solar::from_ymd(year as i64, 6, 1);
    let lu = sol.get_lunar();
    let gz = lu.get_year_in_gan_zhi();
    match jiazi_no(&gz) {
        Some(n) => format!("{}年（{}）　{}", gz, lu.get_year_sheng_xiao(), format!("第{}甲子", n)),
        None => format!("{}年", gz),
    }
}

fn lunar_month_gz(year: i32, month: u32) -> String {
    let sol = solar::from_ymd(year as i64, month as i64, 15);
    let lu = sol.get_lunar();
    let gz = lu.get_month_in_gan_zhi();
    match jiazi_no(&gz) {
        Some(n) => format!("{}月　农历{}月　第{}甲子", gz, lu.get_month_in_chinese(), n),
        None => format!("{}月", gz),
    }
}

/* ---------- 竖排文字 / 汉字数字 ---------- */

fn vtext(p: &egui::Painter, x: f32, y: f32, s: &str, size: f32, color: egui::Color32, lh: f32) -> f32 {
    for (i, ch) in s.chars().enumerate() {
        p.text(
            pos2(x, y + i as f32 * lh),
            Align2::CENTER_TOP,
            ch.to_string(),
            FontId::proportional(size),
            color,
        );
    }
    y + s.chars().count() as f32 * lh
}

fn cn_year(y: i64) -> String {
    const D: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    y.to_string()
        .chars()
        .filter_map(|c| c.to_digit(10).map(|n| D[n as usize]))
        .collect()
}

fn cn_month(m: i64) -> String {
    const M: [&str; 13] = [
        "", "正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "十一", "十二",
    ];
    let leap = m < 0;
    let i = (m.abs() as usize).clamp(1, 12);
    if leap {
        format!("闰{}月", M[i])
    } else {
        format!("{}月", M[i])
    }
}

/* ---------- 星期配色 ---------- */

/// 年历页眉用：黄帝纪元（公历 + 2697）
fn year_meta(year: i64) -> i64 {
    year + 2697
}

/// 周六、周日为周末（红），周一到周五为平日（绿）
fn is_weekend(wd: chrono::Weekday) -> bool {
    use chrono::Weekday::{Sat, Sun};
    matches!(wd, Sat | Sun)
}

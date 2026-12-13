//! 万年历：年历 / 月历 / 日历（含六十甲子干支）

use chrono::{Datelike, Local, NaiveDate};
use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use lunar_rust::lunar::LunarRefHelper;
use lunar_rust::solar::{self, SolarRefHelper};

use crate::theme::{ACCENT, BAD, DIM, GOOD, MUTED, TXT, WARM};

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
    pub fn open_today(&mut self) {
        let today = Local::now().date_naive();
        self.open = true;
        self.goto(today);
    }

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
            });
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(6.0);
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
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("{}年  {}", self.year, gz))
                    .size(16.0)
                    .color(TXT),
            );
        });
        ui.add_space(6.0);
        let cw = ((ui.available_width() - 24.0) / 4.0).floor().clamp(90.0, 160.0);
        let ch = (cw * 0.64).clamp(70.0, 100.0);
        let mut pick: Option<u32> = None;
        for row in 0..3 {
            ui.horizontal(|ui| {
                for col in 0..4 {
                    let idx = row * 4 + col;
                    let m = &months[idx];
                    let (rect, resp) = ui.allocate_exact_size(vec2(cw, ch), Sense::click());
                    let p = ui.painter();
                    let bg = if resp.hovered() {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 10)
                    };
                    p.rect_filled(rect.shrink(3.0), CornerRadius::same(10), bg);
                    let cx = rect.center().x;
                    p.text(
                        pos2(cx, rect.top() + ch * 0.10),
                        Align2::CENTER_TOP,
                        format!("{}月", m.month),
                        FontId::proportional(17.0),
                        TXT,
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * 0.36),
                        Align2::CENTER_TOP,
                        &m.lunar,
                        FontId::proportional(11.5),
                        MUTED,
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * 0.55),
                        Align2::CENTER_TOP,
                        &m.gz,
                        FontId::proportional(10.5),
                        ACCENT,
                    );
                    p.text(
                        pos2(cx, rect.top() + ch * 0.74),
                        Align2::CENTER_TOP,
                        &m.jq,
                        FontId::proportional(9.5),
                        DIM,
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
                    .color(TXT),
            );
            ui.label(egui::RichText::new(format!("　{}", gz)).size(12.0).color(MUTED));
        });
        ui.add_space(6.0);

        let cw = ((ui.available_width() - 24.0) / 7.0).floor().clamp(46.0, 92.0);
        let ch = (cw * 0.64).clamp(40.0, 58.0);
        ui.horizontal(|ui| {
            for w in ["一", "二", "三", "四", "五", "六", "日"] {
                let (rect, _) = ui.allocate_exact_size(vec2(cw, 20.0), Sense::hover());
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    w,
                    FontId::proportional(11.0),
                    DIM,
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
        let no = |gz: &str| jiazi_no(gz).map(|n| format!("（第{}甲子）", n)).unwrap_or_default();

        ui.label(
            egui::RichText::new(format!(
                "{}年{}月{}日　{}",
                d.year(),
                d.month(),
                d.day(),
                WK[d.weekday().num_days_from_monday() as usize]
            ))
            .size(15.0)
            .color(TXT),
        );
        ui.label(
            egui::RichText::new(format!(
                "农历 {}{}月{}　{}年",
                lu.get_year_in_gan_zhi(),
                lu.get_month_in_chinese(),
                lu.get_day_in_chinese(),
                lu.get_year_sheng_xiao()
            ))
            .size(13.0)
            .color(MUTED),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!("{}{}　{}{}　{}{}", y_gz, no(&y_gz), m_gz, no(&m_gz), d_gz, no(&d_gz)))
                .size(13.5)
                .color(ACCENT),
        );
        ui.label(
            egui::RichText::new(format!(
                "纳音 {}　值神 {}（{}）　建除 {}　星宿 {}",
                lu.get_day_na_yin(),
                lu.get_day_tian_shen(),
                lu.get_day_tian_shen_luck(),
                lu.get_zhi_xing(),
                lu.get_xiu()
            ))
            .size(12.0)
            .color(MUTED),
        );
        ui.add_space(6.0);
        let yi = lu.get_day_yi(None).join(" ");
        let ji = lu.get_day_ji(None).join(" ");
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("宜").size(13.0).color(GOOD));
            ui.label(egui::RichText::new(if yi.is_empty() { "无" } else { &yi }).size(13.0).color(TXT));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("忌").size(13.0).color(BAD));
            ui.label(egui::RichText::new(if ji.is_empty() { "无" } else { &ji }).size(13.0).color(TXT));
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!(
                "冲{}煞{}　财神{}　喜神{}　福神{}",
                lu.get_day_chong_desc(),
                lu.get_day_sha(),
                lu.get_day_position_cai_desc(),
                lu.get_day_position_xi_desc(),
                lu.get_day_position_fu_desc(None)
            ))
            .size(12.0)
            .color(DIM),
        );
        ui.label(
            egui::RichText::new(format!("彭祖 {}", format!("{}　{}", lu.get_peng_zu_gan(), lu.get_peng_zu_zhi())))
                .size(12.0)
                .color(DIM),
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
        if !extra.is_empty() {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(extra.join("　")).size(12.0).color(WARM));
        }
    }
}

/* ---------- 单元绘制 ---------- */

fn draw_cell(ui: &egui::Ui, rect: Rect, hovered: bool, selected: bool, c: &DayCell, today: NaiveDate) {
    let p = ui.painter();
    let s = (rect.height() / 56.0).clamp(0.72, 1.05);
    let bg = if selected {
        Color32::from_rgba_unmultiplied(88, 210, 255, 46)
    } else if hovered {
        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 9)
    };
    p.rect_filled(rect.shrink(2.0), CornerRadius::same(8), bg);
    if selected {
        p.rect_stroke(
            rect.shrink(2.0),
            CornerRadius::same(8),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(88, 210, 255, 150)),
            StrokeKind::Inside,
        );
    }
    let is_today = c.date == today;
    let num_color = if is_today { ACCENT } else { TXT };
    p.text(
        pos2(rect.left() + 7.0 * s, rect.top() + 4.0 * s),
        Align2::LEFT_TOP,
        c.day.to_string(),
        FontId::proportional(15.0 * s),
        num_color,
    );
    let sub_color = match c.kind {
        1 => ACCENT,
        2 => WARM,
        _ => MUTED,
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
        DIM,
    );
    if c.first {
        p.circle_filled(pos2(rect.right() - 7.0 * s, rect.bottom() - 9.0 * s), 2.2 * s, WARM);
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

/* ---------- 窗口 ---------- */

pub fn window(ctx: &egui::Context, st: &mut CalState) {
    if !st.open {
        return;
    }
    let mut open = true;
    let frame = egui::Frame::new()
        .fill(Color32::from_rgb(15, 24, 50))
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 46),
        ))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(14));
    let w = (ctx.viewport_rect().width() - 52.0).clamp(340.0, 664.0);
    egui::Window::new("万年历 · 甲子")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_min_width(w - 28.0);
            ui.set_max_width(w - 28.0);
            st.ui(ui);
        });
    if !open {
        st.open = false;
    }
}

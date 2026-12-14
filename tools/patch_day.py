import io, re

p = r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\src\calendar.rs"
s = io.open(p, encoding="utf-8").read()

NEW_DAY = r'''    fn day_ui(&mut self, ui: &mut egui::Ui) {
        let d = self.day;
        let sol = solar::from_ymd(d.year() as i64, d.month() as i64, d.day() as i64);
        let lu = sol.get_lunar();
        const WK: [&str; 7] = [
            "星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日",
        ];
        let wk = WK[d.weekday().num_days_from_monday() as usize];
        let red = th::bad();
        let cream = Color32::from_rgb(0xFF, 0xF4, 0xE6);

        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 176.0), Sense::hover());
        let cx = rect.center().x;
        let num_y = rect.top() + 112.0;
        let p = ui.painter().clone();

        // 顶部日期胶囊
        let pill = Rect::from_center_size(pos2(cx, rect.top() + 17.0), vec2(186.0, 31.0));
        let pill_resp = ui.interact(pill, ui.id().with("day-pill"), Sense::click());
        p.rect_filled(
            pill,
            CornerRadius::same(7),
            th::ink(if pill_resp.hovered() { 18 } else { 6 }),
        );
        p.rect_stroke(
            pill,
            CornerRadius::same(7),
            Stroke::new(1.0, th::ink(70)),
            StrokeKind::Inside,
        );
        p.text(
            pos2(cx - 8.0, pill.center().y),
            Align2::CENTER_CENTER,
            format!("{}年{}月{}日", d.year(), d.month(), d.day()),
            FontId::proportional(13.0),
            th::txt(),
        );
        p.add(egui::Shape::convex_polygon(
            vec![
                pos2(pill.right() - 20.0, pill.center().y - 3.0),
                pos2(pill.right() - 11.0, pill.center().y - 3.0),
                pos2(pill.right() - 15.5, pill.center().y + 3.0),
            ],
            th::muted(),
            Stroke::NONE,
        ));
        if pill_resp.clicked() {
            self.open_today_keep_view();
        }

        // 左右翻日
        for (c, idn, dir) in [
            (pos2(cx - 168.0, num_y), "day-prev", -1i32),
            (pos2(cx + 168.0, num_y), "day-next", 1i32),
        ] {
            let hit = Rect::from_center_size(c, vec2(40.0, 40.0));
            let r = ui.interact(hit, ui.id().with(idn), Sense::click());
            if r.hovered() {
                p.circle_filled(c, 17.0, th::ink(16));
            }
            let stroke = Stroke::new(1.6, red);
            p.circle_stroke(c, 17.0, stroke);
            let dx = 4.5 * dir as f32;
            p.add(egui::Shape::line(
                vec![
                    pos2(c.x - dx, c.y - 6.0),
                    pos2(c.x + dx, c.y),
                    pos2(c.x - dx, c.y + 6.0),
                ],
                stroke,
            ));
            if r.clicked() {
                self.step(dir);
            }
        }

        // 大号日：同一位置错开一点再写一遍，当作加粗
        let big = FontId::proportional(84.0);
        for off in [0.0f32, 1.2] {
            p.text(
                pos2(cx + off, num_y),
                Align2::CENTER_CENTER,
                d.day().to_string(),
                big.clone(),
                red,
            );
        }

        // 左：年、月干支　右：日干支、黄道
        p.text(
            pos2(rect.left() + 22.0, num_y - 12.0),
            Align2::LEFT_CENTER,
            format!("{}年", lu.get_year_in_gan_zhi()),
            FontId::proportional(11.0),
            th::muted(),
        );
        p.text(
            pos2(rect.left() + 22.0, num_y + 10.0),
            Align2::LEFT_CENTER,
            format!("{}月", lu.get_month_in_gan_zhi()),
            FontId::proportional(11.0),
            th::muted(),
        );
        p.text(
            pos2(rect.right() - 22.0, num_y - 12.0),
            Align2::RIGHT_CENTER,
            format!("{}日", lu.get_day_in_gan_zhi()),
            FontId::proportional(11.0),
            th::muted(),
        );
        let luck = lu.get_day_tian_shen_luck();
        let (luck_txt, luck_col) = if luck == "吉" {
            ("黄道吉日", red)
        } else {
            ("黑道凶日", th::dim())
        };
        p.text(
            pos2(rect.right() - 22.0, num_y + 10.0),
            Align2::RIGHT_CENTER,
            luck_txt,
            FontId::proportional(11.0),
            luck_col,
        );

        ui.add_space(4.0);

        // 彭祖百忌
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("彭祖百忌").size(11.5).color(th::dim()));
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(format!("{}　{}", lu.get_peng_zu_gan(), lu.get_peng_zu_zhi()))
                    .size(14.5)
                    .color(th::txt()),
            );
        });

        // 宜 / 忌
        let yi = lu.get_day_yi(None).join(" ");
        let ji = lu.get_day_ji(None).join(" ");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("宜").size(13.0).color(th::good()));
            ui.label(
                egui::RichText::new(if yi.is_empty() { "无" } else { &yi })
                    .size(13.0)
                    .color(th::txt()),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("忌").size(13.0).color(th::bad()));
            ui.label(
                egui::RichText::new(if ji.is_empty() { "无" } else { &ji })
                    .size(13.0)
                    .color(th::txt()),
            );
        });

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!(
                "冲{}煞{}　值神{}（{}）　财神{}　喜神{}　福神{}",
                lu.get_day_chong_desc(),
                lu.get_day_sha(),
                lu.get_day_tian_shen(),
                luck,
                lu.get_day_position_cai_desc(),
                lu.get_day_position_xi_desc(),
                lu.get_day_position_fu_desc(None)
            ))
            .size(11.0)
            .color(th::dim()),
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
            ui.label(
                egui::RichText::new(extra.join("　"))
                    .size(11.5)
                    .color(th::warm()),
            );
        }

        // 底部横条：农历 / 生肖章 / 星期（周末红、平日绿）
        ui.add_space(10.0);
        let (brect, _) = ui.allocate_exact_size(vec2(w, 78.0), Sense::hover());
        let bp = ui.painter().clone();
        let fill = banner_fill(d.weekday());
        bp.rect_filled(brect, CornerRadius::same(6), fill);
        bp.rect_stroke(
            brect,
            CornerRadius::same(6),
            Stroke::new(1.0, cream.gamma_multiply(0.45)),
            StrokeKind::Inside,
        );
        let cy = brect.center().y;

        bp.text(
            pos2(brect.left() + 18.0, cy - 13.0),
            Align2::LEFT_CENTER,
            format!(
                "农历{}年{}月",
                cn_year(lu.get_year() as i32),
                cn_month(&lu.get_month_in_chinese())
            ),
            FontId::proportional(10.5),
            cream,
        );
        let day_txt = format!("{}日", lu.get_day_in_chinese());
        for off in [0.0f32, 0.9] {
            bp.text(
                pos2(brect.left() + 18.0 + off, cy + 12.0),
                Align2::LEFT_CENTER,
                &day_txt,
                FontId::proportional(18.0),
                cream,
            );
        }
        for off in [0.0f32, 0.9] {
            bp.text(
                pos2(brect.right() - 18.0 - off, cy),
                Align2::RIGHT_CENTER,
                wk,
                FontId::proportional(18.0),
                cream,
            );
        }

        // 中间生肖章（按当日冲的生肖）
        let m = pos2(brect.center().x, cy);
        bp.circle_filled(m, 29.0, cream);
        bp.circle_stroke(m, 29.0, Stroke::new(1.2, fill));
        let sx = lu.get_day_chong_sheng_xiao();
        bp.text(
            pos2(m.x, m.y - 8.0),
            Align2::CENTER_CENTER,
            &sx,
            FontId::proportional(17.0),
            fill,
        );
        bp.text(
            pos2(m.x, m.y + 13.0),
            Align2::CENTER_CENTER,
            format!("冲{}", sx),
            FontId::proportional(8.5),
            fill,
        );
    }
'''

start = s.index("    fn day_ui(&mut self, ui: &mut egui::Ui) {")
end = s.index("/* ---------- 单元绘制 ---------- */")
assert s[end - 4:end].strip() == "}", repr(s[end - 8:end])
tail = s[end:]
s = s[:start] + NEW_DAY + "}\n\n" + tail

# 导入 Color32
s = s.replace(
    "use egui::{\n    Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2,\n};",
    "use egui::{\n    Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2,\n};",
)
assert "Align2, Color32, CornerRadius" in s, "import patch failed"

# 月历表头：六、日红，一~五绿
new_head = '''            for (i, w) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(vec2(cw, 20.0), Sense::hover());
                let col = if i >= 5 { th::bad() } else { th::good() };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    w,
                    FontId::proportional(11.0),
                    col,
                );
            }'''
m = re.search(
    r'            for w in \["一", "二", "三", "四", "五", "六", "日"\] \{.*?\n            \}', s, re.S
)
assert m, "month header not found"
s = s[: m.start()] + new_head + s[m.end():]

# 月历日期数字：周末红、平日绿（今天仍用强调色）
old = "    let num_color = if is_today { th::accent() } else { th::txt() };"
new = "    let num_color = if is_today {\n        th::accent()\n    } else {\n        weekday_color(c.date.weekday())\n    };"
assert old in s
s = s.replace(old, new)

helpers = r'''
/* ---------- 星期配色 ---------- */

/// 周六、周日红，周一至周五绿
fn weekday_color(wd: chrono::Weekday) -> Color32 {
    use chrono::Weekday::{Sat, Sun};
    if matches!(wd, Sat | Sun) {
        th::bad()
    } else {
        th::good()
    }
}

/// 底部横条底色：周末红、平日绿，压暗一点好托白字
fn banner_fill(wd: chrono::Weekday) -> Color32 {
    use chrono::Weekday::{Sat, Sun};
    let base = if matches!(wd, Sat | Sun) {
        th::bad()
    } else {
        th::good()
    };
    let f = if th::cur().light { 0.72 } else { 0.80 };
    Color32::from_rgb(
        (base.r() as f32 * f) as u8,
        (base.g() as f32 * f) as u8,
        (base.b() as f32 * f) as u8,
    )
}

/// 2026 -> 二零二六
fn cn_year(y: i32) -> String {
    const D: [&str; 10] = ["〇", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    y.to_string()
        .chars()
        .map(|c| D[c.to_digit(10).unwrap_or(0) as usize])
        .collect()
}

/// 冬月、腊月改数字写法
fn cn_month(m: &str) -> &str {
    match m {
        "冬" => "十一",
        "腊" => "十二",
        other => other,
    }
}
'''
s = s + helpers
io.open(p, "w", encoding="utf-8", newline="\n").write(s)
print("patched")
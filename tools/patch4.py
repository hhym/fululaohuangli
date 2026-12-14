import pathlib

root = pathlib.Path(r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli")
p = root / "src" / "calendar.rs"
s = p.read_text(encoding="utf-8")

start_mark = "        // 彭祖百忌"
end_mark = "        if nav != 0 {"
i = s.index(start_mark)
j = s.index(end_mark, i)

tail = '''        // 彭祖百忌
        let pengzu = format!("{}  {}", lu.get_peng_zu_gan(), lu.get_peng_zu_zhi());
        let (zr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
        {
            let p = ui.painter();
            let cx = zr.center().x;
            p.text(
                pos2(cx, zr.top()),
                Align2::CENTER_TOP,
                "彭祖百忌",
                FontId::proportional(10.5),
                th::dim(),
            );
            p.text(
                pos2(cx, zr.top() + 15.0),
                Align2::CENTER_TOP,
                pengzu,
                FontId::proportional(12.5),
                th::muted(),
            );
        }

        // 红色横带：农历 / 生肖徽标 / 星期
        ui.add_space(8.0);
        let (br, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::hover());
        {
            let p = ui.painter();
            p.rect_filled(br, CornerRadius::same(10), th::seal());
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
                th::seal(),
            );
            p.text(
                pos2(bc.x, bc.y + 15.0),
                Align2::CENTER_CENTER,
                format!("冲{}", chong),
                FontId::proportional(9.0),
                th::seal(),
            );
        }

        // 宜 / 忌
        let yi = lu.get_day_yi(None).join(" ");
        let ji = lu.get_day_ji(None).join(" ");
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(egui::RichText::new("宜").size(14.0).color(th::good()));
            ui.label(
                egui::RichText::new(if yi.is_empty() { "无" } else { &yi })
                    .size(13.0)
                    .color(th::txt()),
            );
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(egui::RichText::new("忌").size(14.0).color(th::bad()));
            ui.label(
                egui::RichText::new(if ji.is_empty() { "无" } else { &ji })
                    .size(13.0)
                    .color(th::txt()),
            );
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

'''
s = s[:i] + tail + s[j:]
p.write_text(s, encoding="utf-8")
print("ok")
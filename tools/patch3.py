import pathlib

root = pathlib.Path(r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli")
p = root / "src" / "calendar.rs"
s = p.read_text(encoding="utf-8")

start_mark = "        // 彭祖百忌"
end_mark = "        if nav != 0 {"
i = s.index(start_mark)
j = s.index(end_mark, i)

new_tail = '''        // 彭祖百忌 + 细项：painter 直绘（同一行反复居中，用 label 会出现重影）
        let info1 = format!(
            "纳音 {}　值神 {}（{}）　建除 {}　星宿 {}",
            lu.get_day_na_yin(),
            lu.get_day_tian_shen(),
            luck,
            lu.get_zhi_xing(),
            lu.get_xiu()
        );
        let info2 = format!(
            "冲{}煞{}　财神{}　喜神{}　福神{}",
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
        let extra_txt = extra.join("　");

        let mut h = 16.0 + 19.0 + 6.0 + 15.0 + 3.0 + 15.0;
        if !extra_txt.is_empty() {
            h += 4.0 + 16.0;
        }
        let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        let p = ui.painter();
        let cx = tr.center().x;
        let mut y = tr.top();
        p.text(
            pos2(cx, y),
            Align2::CENTER_TOP,
            "彭祖百忌",
            FontId::proportional(10.5),
            th::dim(),
        );
        y += 16.0;
        p.text(
            pos2(cx, y),
            Align2::CENTER_TOP,
            format!("{}　{}", lu.get_peng_zu_gan(), lu.get_peng_zu_zhi()),
            FontId::proportional(12.5),
            th::muted(),
        );
        y += 19.0 + 6.0;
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

'''
s = s[:i] + new_tail + s[j:]
p.write_text(s, encoding="utf-8")
print("ok")
import io, pathlib

root = pathlib.Path(r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli")
src = (root / "src" / "calendar.rs").read_text(encoding="utf-8")
frag = (root / "tools" / "day_ui_fragment.txt").read_text(encoding="utf-8").rstrip() + "\n"

mark = "    fn day_ui(&mut self, ui: &mut egui::Ui) {"
start = src.index(mark)
end_mark = "\n}\n\n/* ---------- 单元绘制 ---------- */"
end = src.index(end_mark, start)

new = src[:start] + frag + "\n}" + src[end + 2:]

helpers = '''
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
'''
if "fn cn_month" not in new:
    new = new.rstrip() + "\n" + helpers

(root / "src" / "calendar.rs").write_text(new, encoding="utf-8")
print("ok", len(new))
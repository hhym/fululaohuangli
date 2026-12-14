import io, re

root = r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\src"

# ---------- theme.rs: 加一个「平日绿」 ----------
tp = root + r"\theme.rs"
t = io.open(tp, encoding="utf-8").read()
if "pub fn moss()" not in t:
    t = t.replace(
        "/// 红带上的米白字",
        """/// 平日的松绿：周一到周五的横带用它（比 good() 压暗，好托米白字）
pub fn moss() -> Color32 {
    if cur().light {
        Color32::from_rgb(0x33, 0x66, 0x43)
    } else {
        Color32::from_rgb(0x3A, 0x76, 0x50)
    }
}

/// 红带上的米白字""",
        1,
    )
    io.open(tp, "w", encoding="utf-8", newline="\n").write(t)
    print("theme.rs: moss() added")

# ---------- calendar.rs ----------
p = root + r"\calendar.rs"
s = io.open(p, encoding="utf-8").read()

# 1) 把红色横带挪到最下面（彭祖 → 宜忌 → 细项 → 横带）
b0 = s.index("        // 红色横带")
b1 = s.index("        // 宜 / 忌")
block = s[b0:b1]
s = s[:b0] + s[b1:]
anchor = "        if nav != 0 {"
assert anchor in s
s = s.replace(anchor, block + anchor, 1)

# 2) 横带按星期取色：周末朱红、平日松绿
block_new = block.replace(
    "        // 红色横带：农历 / 生肖徽标 / 星期",
    "        // 底部横带：周末朱红、周一到周五松绿",
).replace(
    "        ui.add_space(8.0);\n        let (br, _)",
    "        ui.add_space(10.0);\n        let band = if is_weekend(d.weekday()) { th::seal() } else { th::moss() };\n        let (br, _)",
)
block_new = block_new.replace("th::seal()", "band")
assert "let band = if is_weekend" in block_new
s = s.replace(block, block_new, 1)

# 3) 月历表头：六、日红，一~五绿
header_old = '''            for w in ["一", "二", "三", "四", "五", "六", "日"] {
                let (rect, _) = ui.allocate_exact_size(vec2(cw, 20.0), Sense::hover());
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    w,
                    FontId::proportional(11.0),
                    th::dim(),
                );
            }'''
header_new = '''            for (i, w) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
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
assert header_old in s, "header not found"
s = s.replace(header_old, header_new, 1)

# 4) 月历日号：周末红、平日绿（今天仍用强调色）
num_old = "    let num_color = if is_today { th::accent() } else { th::txt() };"
num_new = """    let num_color = if is_today {
        th::accent()
    } else if is_weekend(c.date.weekday()) {
        th::bad()
    } else {
        th::good()
    };"""
assert num_old in s, "num_color not found"
s = s.replace(num_old, num_new, 1)

# 5) 辅助函数
if "fn is_weekend(" not in s:
    s += '''
/* ---------- 星期配色 ---------- */

/// 周六、周日为周末（红），周一到周五为平日（绿）
fn is_weekend(wd: chrono::Weekday) -> bool {
    use chrono::Weekday::{Sat, Sun};
    matches!(wd, Sat | Sun)
}
'''
io.open(p, "w", encoding="utf-8", newline="\n").write(s)
print("calendar.rs patched")
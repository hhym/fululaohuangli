import io
p = r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\src\clock.rs"
s = io.open(p, encoding="utf-8").read()
s = s.replace("ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover())",
              "ui.allocate_exact_size(vec2(ui.available_width(), 88.0), Sense::hover())")
# 大字：字号收一档，秒底对齐
s = s.replace("let f_main = egui::FontId::proportional(84.0 * s);", "let f_main = egui::FontId::proportional(72.0 * s);")
s = s.replace("let f_sec = egui::FontId::proportional(32.0 * s);", "let f_sec = egui::FontId::proportional(28.0 * s);")
s = s.replace("let bottom = center.y + 34.0 * s;", "let bottom = center.y + 28.0 * s;")
s = s.replace("g_sec.size().y - 4.0 * s),", "g_sec.size().y - 2.0 * s),")
# 翻页卡：整组缩一点
s = s.replace("let tw = 52.0 * s;", "let tw = 47.0 * s;")
s = s.replace("let th = 76.0 * s;", "let th = 70.0 * s;")
s = s.replace("let colon_w = 16.0 * s;", "let colon_w = 14.0 * s;")
s = s.replace("egui::FontId::proportional(46.0 * s),", "egui::FontId::proportional(42.0 * s),")
io.open(p, "w", encoding="utf-8", newline="\n").write(s)
print("ok")
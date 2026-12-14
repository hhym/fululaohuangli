import io
root = r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\src"

c = root + r"\clock.rs"
s = io.open(c, encoding="utf-8").read()
s = s.replace("ui.allocate_exact_size(vec2(ui.available_width(), 88.0), Sense::hover())",
              "ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::hover())")
s = s.replace(".inner_margin(egui::Margin::symmetric(18, 12))", ".inner_margin(egui::Margin::symmetric(18, 10))")
s = s.replace("        ui.add_space(10.0);\n\n        ui.vertical_centered", "        ui.add_space(8.0);\n\n        ui.vertical_centered")
io.open(c, "w", encoding="utf-8", newline="\n").write(s)

k = root + r"\calendar.rs"
s = io.open(k, encoding="utf-8").read()
s = s.replace("ui.allocate_exact_size(vec2(ui.available_width(), 106.0), Sense::hover())",
              "ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::hover())")
s = s.replace("ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::hover())",
              "ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover())")
s = s.replace("ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover())",
              "ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover())")
io.open(k, "w", encoding="utf-8", newline="\n").write(s)

e = root + r"\extras.rs"
s = io.open(e, encoding="utf-8").read()
s = s.replace("    let ch = 78.0;", "    let ch = 70.0;")
io.open(e, "w", encoding="utf-8", newline="\n").write(s)
print("ok")
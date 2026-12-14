import pathlib, re
m = pathlib.Path("src/main.rs")
s = m.read_text(encoding="utf-8")
i = s.index("        // DBG_PENGZU")
j = s.index("        // 秒数要走字", i)
s = s[:i] + s[j:]
s = s.replace('.anchor(Align2::LEFT_TOP, egui::vec2(20.0, 60.0))', '.anchor(Align2::LEFT_TOP, egui::vec2(20.0, 60.0))')
m.write_text(s, encoding="utf-8")

c = pathlib.Path("src/calendar.rs")
t = c.read_text(encoding="utf-8")
t = t.replace('''                pengzu,
                FontId::proportional(12.5),''', '''                pengzu,
                FontId::proportional(13.0),''')
c.write_text(t, encoding="utf-8")
print("ok")

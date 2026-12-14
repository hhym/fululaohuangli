import pathlib
m = pathlib.Path("src/main.rs")
s = m.read_text(encoding="utf-8")
s = s.replace('.with_inner_size([780.0, 940.0])', '.with_inner_size([780.0, 1000.0])')
s = s.replace('''            ui.add_space(2.0);
            ui.label(RichText::new("万年历 · 六十甲子 · 宜忌冲煞").size(11.5).color(th::dim()));
            ui.add_space(6.0);''', '''            ui.add_space(6.0);''')
m.write_text(s, encoding="utf-8")

c = pathlib.Path("src/calendar.rs")
t = c.read_text(encoding="utf-8")
t = t.replace('''                "彭祖百忌",
                FontId::proportional(10.5),''', '''                "彭祖百忌",
                FontId::proportional(11.0),''')
c.write_text(t, encoding="utf-8")
print("ok")

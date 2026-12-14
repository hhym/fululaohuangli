import pathlib
p = pathlib.Path("src/main.rs")
s = p.read_text(encoding="utf-8")
if "DBG_PENGZU" not in s:
    add = '''
        // DBG_PENGZU
        egui::Area::new(egui::Id::unique("dbg-pz"))
            .anchor(Align2::LEFT_TOP, egui::vec2(20.0, 60.0))
            .show(ui.ctx(), |ui| {
                let rows = [
                    "辛不合酱主人不尝 酉不会客醉坐颠狂",
                    "辛不合酱，主人不尝 酉不会客，宾主有伤",
                    "甲不开仓财物耗散 乙不栽植千株不长",
                    "子不问卜自惹祸殃 丑不冠带主不还乡",
                    "辛不合酱主人不尝",
                    "酉不会客醉坐颠狂",
                ];
                for (i, r) in rows.iter().enumerate() {
                    let sz = [12.5, 12.5, 12.5, 12.5, 12.5, 12.5][i];
                    ui.label(RichText::new(*r).size(sz).color(th::txt()));
                }
            });
'''
    idx = s.index("        // 秒数要走字，250 ms 一帧足够，也不至于空转")
    s = s[:idx] + add + "\n" + s[idx:]
    p.write_text(s, encoding="utf-8")
    print("added")
else:
    print("exists")

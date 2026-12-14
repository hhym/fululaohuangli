import io, re

p = r"C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\src\clock.rs"
s = io.open(p, encoding="utf-8").read()

NEW = r'''/* ---------- 皮肤二 / 三：发光屏 ---------- */

/// 青霓：冷青字芯 + 青色辉光，数字直接浮在黑屏上
fn pal_cyan() -> (Color32, Color32, Color32) {
    (
        Color32::from_rgb(0x05, 0x0B, 0x11),
        Color32::from_rgb(0x7C, 0xEF, 0xE6),
        Color32::from_rgb(0xDE, 0xFD, 0xF8),
    )
}

/// 琥珀：暖橙字芯 + 橙色辉光，每个数字坐在一块暗色牌子上
fn pal_amber() -> (Color32, Color32, Color32) {
    (
        Color32::from_rgb(0x0A, 0x07, 0x04),
        Color32::from_rgb(0xFF, 0xA5, 0x45),
        Color32::from_rgb(0xFF, 0xD3, 0x93),
    )
}

/// pal = (屏幕底色, 光晕色, 字芯色)；tiles 为真时每位数字加一块暗牌
fn draw_glow(
    p: &egui::Painter,
    time: &str,
    rect: Rect,
    s: f32,
    pal: (Color32, Color32, Color32),
    tiles: bool,
) {
    let (screen_bg, glow, hot) = pal;
    let screen = rect.shrink2(vec2(4.0 * s, 3.0 * s));
    let r = CornerRadius::same((10.0 * s) as u8);
    p.rect_filled(screen, r, screen_bg);
    p.rect_stroke(
        screen,
        r,
        Stroke::new(1.0, glow.gamma_multiply(0.18)),
        StrokeKind::Inside,
    );

    let size = if tiles { 46.0 * s } else { 64.0 * s };
    let f = egui::FontId::proportional(size);
    let mut cell: f32 = 0.0;
    for d in ["0", "8"] {
        cell = cell.max(
            p.layout_no_wrap(d.to_string(), f.clone(), Color32::WHITE)
                .size()
                .x,
        );
    }
    cell += 3.0 * s;

    let gap = if tiles { 7.0 * s } else { 0.0 };
    let colon_cell = if tiles { 13.0 * s } else { cell * 0.40 };
    let total = 6.0 * (cell + gap) + 2.0 * (colon_cell + gap) - gap;
    let mut x = rect.center().x - total * 0.5;
    let cy = rect.center().y;
    let tile_h = rect.height() * 0.93;
    let tile_r = CornerRadius::same((7.0 * s) as u8);

    let glow_a = |a: u8| Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), a);

    for ch in time.chars() {
        if ch == ':' {
            let cx = x + colon_cell * 0.5;
            for dy in [-0.16f32, 0.16] {
                let c = pos2(cx, cy + size * dy);
                for (k, a) in [(3.2, 30u8), (2.1, 80), (1.4, 140)] {
                    if tiles {
                        p.circle_filled(c, 2.2 * s * k, glow_a(a));
                    } else {
                        p.rect_filled(
                            Rect::from_center_size(c, vec2(2.8 * s * k, 2.8 * s * k)),
                            CornerRadius::same(1),
                            glow_a(a),
                        );
                    }
                }
                if tiles {
                    p.circle_filled(c, 2.2 * s, hot);
                } else {
                    p.rect_filled(
                        Rect::from_center_size(c, vec2(2.8 * s, 2.8 * s)),
                        CornerRadius::same(1),
                        hot,
                    );
                }
            }
            x += colon_cell + gap;
        } else {
            let cx = x + cell * 0.5;
            if tiles {
                let tile = Rect::from_center_size(pos2(cx, cy), vec2(cell * 1.05, tile_h));
                p.rect_filled(tile, tile_r, Color32::from_rgb(0x14, 0x0D, 0x06));
                p.rect_stroke(
                    tile,
                    tile_r,
                    Stroke::new(1.0, glow.gamma_multiply(0.22)),
                    StrokeKind::Inside,
                );
            }
            for (k, a) in [(1.22f32, 12u8), (1.12, 26), (1.05, 60)] {
                p.text(
                    pos2(cx, cy),
                    Align2::CENTER_CENTER,
                    ch.to_string(),
                    egui::FontId::proportional(size * k),
                    glow_a(a),
                );
            }
            p.text(pos2(cx, cy), Align2::CENTER_CENTER, ch.to_string(), f.clone(), hot);
            x += cell + gap;
        }
    }
}

'''

start = s.index("/* ---------- 皮肤二：霓虹 ---------- */")
end = s.index("/* ---------- 皮肤三：翻页卡 ---------- */")
s = s[:start] + NEW + s[end:]

# 皮肤清单与分发
s = s.replace(
    'pub const STYLES: [&str; 3] = ["数码管", "霓虹", "翻页"];',
    'pub const STYLES: [&str; 4] = ["数码管", "青霓", "琥珀", "翻页"];',
)
s = s.replace(
    '"neon" | "霓虹" => Some(1),',
    '"cyan" | "青霓" | "neon" => Some(1),\n                "amber" | "琥珀" => Some(2),',
)
s = s.replace('"flip" | "翻页" => Some(2),', '"flip" | "翻页" => Some(3),')
s = s.replace(
    "1 => draw_neon(&p, &c.time, rect, s),",
    "1 => draw_glow(&p, &c.time, rect, s, pal_cyan(), false),\n                2 => draw_glow(&p, &c.time, rect, s, pal_amber(), true),",
)
s = s.replace("2 => draw_flip(&p, &c.time, rect.center(), s),", "3 => draw_flip(&p, &c.time, rect.center(), s),")
io.open(p, "w", encoding="utf-8", newline="\n").write(s)
print("ok")
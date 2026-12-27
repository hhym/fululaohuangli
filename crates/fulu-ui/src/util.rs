//! 颜色与数值小工具：混色、提亮压深、亮度判断、hex 解析。

use egui::Color32;

/// 线性插值混色，`t` 在 0..=1，0 取 `a`、1 取 `b`。
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

/// 朝白色提亮。
pub fn lighten(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::WHITE, t)
}

/// 朝黑色压深。
pub fn darken(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::BLACK, t)
}

/// 相对亮度（0..=1），按 sRGB 感知权重。
pub fn luminance(c: Color32) -> f32 {
    (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0
}

/// 是不是浅色，用来决定文字该压深还是提亮。
pub fn is_light(c: Color32) -> bool {
    luminance(c) > 0.55
}

/// 让 `fg` 在 `bg` 上足够可读：对比不足就逐步往反方向推，
/// 凑够亮度差就停手——一步推到底会把原本饱和的颜色洗成另一回事。
pub fn readable(fg: Color32, bg: Color32) -> Color32 {
    const NEED: f32 = 0.34;
    let base = luminance(bg);
    let light_bg = is_light(bg);
    let mut best = fg;
    for i in 0..=10 {
        let t = i as f32 * 0.05;
        let c = if light_bg { darken(fg, t) } else { lighten(fg, t) };
        best = c;
        if (luminance(c) - base).abs() >= NEED {
            return c;
        }
    }
    best
}

/// 带透明度的同色。
pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// 解析 `#RRGGBB` / `RRGGBB` / `#RGB`。
pub fn hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Color32::from_rgb(r, g, b))
        }
        3 => {
            let d = |i: usize| u8::from_str_radix(&s[i..i + 1].repeat(2), 16).ok();
            Some(Color32::from_rgb(d(0)?, d(1)?, d(2)?))
        }
        _ => None,
    }
}

/// 输出 `#RRGGBB`，写配置/日志用。
pub fn to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// 数字补零，时钟用。
pub fn pad2(v: u32) -> String {
    format!("{v:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let c = hex("#1E2A38").unwrap();
        assert_eq!(to_hex(c), "#1E2A38");
        assert_eq!(hex("1e2a38"), Some(c));
        assert!(hex("nope").is_none());
    }

    #[test]
    fn light_and_dark() {
        assert!(is_light(Color32::WHITE));
        assert!(!is_light(Color32::BLACK));
        assert_eq!(mix(Color32::BLACK, Color32::WHITE, 0.5), Color32::from_rgb(128, 128, 128));
    }
}

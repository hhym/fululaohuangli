//! 铜钱课：六枚铜钱摇一卦（金钱课，64 卦）、五枚铜钱掷一课（观音灵课，32 课）
//!
//! 两副钱只差枚数，掷法一样：一枚铜钱落地，阳面（有字的「字」面）记阳、阴面（「幕」面）记阴。
//! 六枚从下往上排成六爻 → 64 卦；五枚按金木水火土五位排成课象 → 32 课。
//! 这里只管画钱和翻滚动画，卦名与签文由 `chouqian::coin_draw` 去查。

use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};

use crate::theme as th;

/// 真钱图样：正面带篆书（字面），背面光素（幕面）。
/// 直接内嵌成 128×128 的裸 RGBA，省掉 png 解码依赖（离线编译）与解码耗时。
const FACE_RGBA: &[u8] = include_bytes!("../assets/coin_face.rgba");
const BACK_RGBA: &[u8] = include_bytes!("../assets/coin_back.rgba");
const TEX: usize = 128;

fn coin_tex(ctx: &egui::Context, face: bool) -> egui::TextureHandle {
    let id = egui::Id::new(if face { "coin-tex-face" } else { "coin-tex-back" });
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    let img = egui::ColorImage::from_rgba_unmultiplied(
        [TEX, TEX],
        if face { FACE_RGBA } else { BACK_RGBA },
    );
    let t = ctx.load_texture(
        if face { "coin-face" } else { "coin-back" },
        img,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// 一副钱：六枚（金钱课）还是五枚（观音灵课）
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Deck {
    #[default]
    Six,
    Five,
}

impl Deck {
    pub const ALL: [Deck; 2] = [Deck::Six, Deck::Five];

    pub fn n(self) -> usize {
        match self {
            Deck::Six => 6,
            Deck::Five => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Deck::Six => "金钱课",
            Deck::Five => "观音灵课",
        }
    }

    /// 下拉里显示的全名
    pub fn label(self) -> &'static str {
        match self {
            Deck::Six => "六枚 · 金钱课",
            Deck::Five => "五枚 · 观音灵课",
        }
    }

    pub fn count_word(self) -> &'static str {
        match self {
            Deck::Six => "六枚",
            Deck::Five => "五枚",
        }
    }
}

pub struct CoinDeck {
    pub deck: Deck,
    /// 每枚钱的落面：true = 字（阳），false = 幕（阴）；下标 0 是初爻/首位
    pub faces: Vec<bool>,
    /// 掷出时刻；None = 静置
    pub start: Option<f64>,
}

impl Default for CoinDeck {
    fn default() -> Self {
        Self {
            deck: Deck::Six,
            faces: vec![false; Deck::Six.n()],
            start: None,
        }
    }
}

/// 掷钱时长：墨水屏三张定格，普通屏连翻
pub fn toss_secs() -> f64 {
    if crate::eink::on() {
        1.5
    } else {
        0.9
    }
}

impl CoinDeck {
    pub fn resize(&mut self) {
        self.faces = vec![false; self.deck.n()];
        self.start = None;
    }

    pub fn tossing(&self, now: f64) -> bool {
        self.start.map_or(false, |s| now - s < toss_secs())
    }

    pub fn progress(&self, now: f64) -> f32 {
        match self.start {
            Some(s) => (((now - s) / toss_secs()) as f32).clamp(0.0, 1.0),
            None => 1.0,
        }
    }
}

/// (钱面色, 边线色, 字色)
fn colors(face: bool) -> (Color32, Color32, Color32) {
    if crate::eink::on() {
        if face {
            (Color32::WHITE, Color32::BLACK, Color32::BLACK)
        } else {
            (Color32::BLACK, Color32::BLACK, Color32::WHITE)
        }
    } else if face {
        (
            Color32::from_rgb(206, 168, 94),
            Color32::from_rgb(96, 74, 30),
            Color32::from_rgb(48, 34, 12),
        )
    } else {
        (
            Color32::from_rgb(44, 43, 40),
            Color32::from_rgb(104, 100, 92),
            Color32::from_rgb(198, 192, 178),
        )
    }
}

/// 还没掷过的钱：只画空圈，免得一进来就摆出一副「全幕」的假结果
fn blank_money(p: &egui::Painter, c: egui::Pos2, r: f32) {
    let outer = Rect::from_center_size(c, vec2(r * 2.0, r * 2.0));
    let rad = CornerRadius::same(r as u8);
    p.add(egui::Shape::rect_filled(
        outer,
        rad,
        if crate::eink::on() {
            Color32::WHITE
        } else {
            th::ink(16)
        },
    ));
    p.add(egui::Shape::rect_stroke(
        outer,
        rad,
        Stroke::new(1.2, th::card_stroke()),
        egui::StrokeKind::Inside,
    ));
    p.add(egui::Shape::rect_stroke(
        Rect::from_center_size(c, vec2(r * 1.42, r * 1.42)),
        CornerRadius::same((r * 0.71) as u8),
        Stroke::new(1.0, th::card_stroke()),
        egui::StrokeKind::Inside,
    ));
}

/// 一枚钱：真钱图样（字面/幕面），翻滚时竖向压扁；tint 用来做「还没掷」的暗钱
fn money_img(
    p: &egui::Painter,
    ctx: &egui::Context,
    c: egui::Pos2,
    r: f32,
    squash: f32,
    face: bool,
    tint: Color32,
) {
    let t = coin_tex(ctx, face);
    let ry = (r * squash).max(r * 0.10);
    p.image(
        t.id(),
        Rect::from_center_size(c, vec2(r * 2.0, ry * 2.0)),
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        tint,
    );
}

/// 墨水屏那套：没有灰阶可用，画成黑白钱（外圆 + 钱缘 + 字/幕）
fn money(p: &egui::Painter, c: egui::Pos2, r: f32, squash: f32, face: bool) {
    let (fill, stroke, text) = colors(face);
    let ry = (r * squash).max(r * 0.10);
    let outer = Rect::from_center_size(c, vec2(r * 2.0, ry * 2.0));
    let rad = |v: f32| CornerRadius::same(v.max(1.0).min(255.0) as u8);
    p.add(egui::Shape::rect_filled(outer, rad(ry), fill));
    p.add(egui::Shape::rect_stroke(
        outer,
        rad(ry),
        Stroke::new(if crate::eink::on() { 2.0 } else { 1.4 }, stroke),
        egui::StrokeKind::Inside,
    ));
    // 内圈：仿铜钱的钱缘，翻滚压扁时一起压
    let inner = Rect::from_center_size(c, vec2(r * 1.42, ry * 1.42));
    p.add(egui::Shape::rect_stroke(
        inner,
        rad(ry * 0.71),
        Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    ));
    // 字 / 幕：压扁到看不清的时候就先不写，看着才像在翻
    if squash > 0.62 {
        p.text(
            c,
            Align2::CENTER_CENTER,
            if face { "字" } else { "幕" },
            FontId::proportional(r * 0.82),
            text,
        );
    }
}

/// 画整副钱。compact = 已经出了结果，钱缩一排让高度给签文。
pub fn view(ui: &mut egui::Ui, now: f64, cd: &CoinDeck, compact: bool, blank: bool) {
    let n = cd.deck.n();
    let (r, gap) = if compact {
        (15.5, 9.0)
    } else {
        match cd.deck {
            Deck::Six => (19.0, 13.0),
            Deck::Five => (18.0, 11.0),
        }
    };
    let per_row = if compact { n } else if n == 6 { 3 } else { 5 };
    let rows = n.div_ceil(per_row);
    let row_h = r * 2.0 + if compact { gap } else { 12.0 };
    let legend = if compact { 0.0 } else { 15.0 };
    let w = per_row as f32 * r * 2.0 + (per_row as f32 - 1.0) * gap;
    let h = rows as f32 * row_h + legend;

    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter();
    let prog = cd.progress(now);
    let hopping = cd.tossing(now);

    for i in 0..n {
        let row = i / per_row;
        let col = i % per_row;
        let in_row = per_row.min(n - row * per_row);
        let row_w = in_row as f32 * r * 2.0 + (in_row as f32 - 1.0) * gap;
        let c = pos2(
            rect.center().x - row_w * 0.5 + col as f32 * (r * 2.0 + gap) + r,
            rect.top() + row as f32 * row_h + r,
        );
        let (squash, face) = if hopping {
            if crate::eink::on() {
                // 墨水屏三张定格：正 → 反 → 正
                let k = (prog * 3.0).floor() as i32;
                (if k % 2 == 0 { 1.0 } else { 0.28 }, if k % 2 == 0 { cd.faces[i] } else { !cd.faces[i] })
            } else {
                let ph = (prog * 3.0 + i as f32 * 0.21).fract();
                let squ = (ph * std::f32::consts::TAU).cos().abs().max(0.08);
                (squ, if ph < 0.5 { cd.faces[i] } else { !cd.faces[i] })
            }
        } else {
            (1.0, cd.faces[i])
        };
        // 翻滚时轻微抛起，落定后归位
        let lift = if hopping {
            (prog * std::f32::consts::PI).sin() * (5.0 + (i % 3) as f32 * 2.5)
        } else {
            0.0
        };
        let at = pos2(c.x, c.y - lift);
        if crate::eink::on() {
            if blank {
                blank_money(p, at, r);
            } else {
                money(p, at, r, squash, face);
            }
        } else if blank {
            // 还没掷：把幕面的暗钱压在那里，别摆出一副已经落定的脸
            money_img(p, ui.ctx(), at, r, 1.0, false, Color32::from_white_alpha(70));
        } else {
            money_img(p, ui.ctx(), at, r, squash, face, Color32::WHITE);
        }
    }

    if !compact && !blank {
        let legend_pos = pos2(rect.center().x, rect.bottom() - 3.0);
        p.text(
            legend_pos,
            Align2::CENTER_BOTTOM,
            "有字（五铢）为阳 · 光背为阴",
            FontId::proportional(10.0),
            th::muted(),
        );
    }
}

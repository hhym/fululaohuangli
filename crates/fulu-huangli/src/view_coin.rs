//! 铜钱卦：签筒旁边的另一套掷卦玩法。
//!
//! 两课同屏切换：
//! - 金钱卦：掷六枚方孔钱，钱文面为阳、背面为阴，六爻成卦，对六十四卦金钱课；
//! - 观音灵课：掷五枚，依「金木水火土」五位定字背，拼谱对三十二感应课。
//!
//! 铜钱是自绘的：外圆内方、有郭有穿，字面写「五」「铢」，背面只留穿和两道纹。

use fulu_ui::prelude::*;

use crate::coin_data::{self, Jin, Ling, EL};

/// 掷一次转多久（秒）
pub const SPIN_SECS: f64 = 1.05;

/// 这一次投掷要转多久：墨水屏不做动画，0 秒直接落定
pub fn spin_secs() -> f64 {
    if crate::eink::on() {
        0.0
    } else {
        SPIN_SECS
    }
}

/// 哪一课
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoinKind {
    /// 文王六十四卦金钱课（六枚）
    Jin,
    /// 观音灵课（五枚）
    Ling,
}

impl CoinKind {
    pub const ALL: [CoinKind; 2] = [CoinKind::Jin, CoinKind::Ling];

    pub fn id(self) -> &'static str {
        match self {
            CoinKind::Jin => "jin",
            CoinKind::Ling => "ling",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoinKind::Jin => "金钱卦",
            CoinKind::Ling => "观音灵课",
        }
    }

    /// 窄屏用的短名（手机上一行放不下「观音灵课」四个字加别的控件）
    pub fn label_short(self) -> &'static str {
        match self {
            CoinKind::Jin => "金钱",
            CoinKind::Ling => "灵课",
        }
    }

    /// 掷几枚
    pub fn coins(self) -> usize {
        match self {
            CoinKind::Jin => 6,
            CoinKind::Ling => 5,
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            CoinKind::Jin => "六枚铜钱 · 文王六十四卦金钱课",
            CoinKind::Ling => "五枚铜钱 · 观世音菩萨感应灵课",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "jin" | "jinqian" | "金钱卦" | "金钱课" => Some(CoinKind::Jin),
            "ling" | "lingke" | "观音灵课" | "灵课" => Some(CoinKind::Ling),
            _ => None,
        }
    }
}


/// 一枚铜钱穿什么衣服：银币（照片写实）、古钱（复古铜锈）、朱砂（朱砂红拓色）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoinStyle {
    Silver,
    Ancient,
    Cinnabar,
}

impl CoinStyle {
    pub const ALL: [CoinStyle; 3] = [CoinStyle::Silver, CoinStyle::Ancient, CoinStyle::Cinnabar];

    pub fn id(self) -> &'static str {
        match self {
            CoinStyle::Silver => "silver",
            CoinStyle::Ancient => "ancient",
            CoinStyle::Cinnabar => "dan",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoinStyle::Silver => "银币",
            CoinStyle::Ancient => "古钱",
            CoinStyle::Cinnabar => "朱砂",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            // 老配置里的 real/photo 就是银币，flat/retro 就是古钱
            "silver" | "real" | "photo" | "银币" | "写实" | "照片" => Some(CoinStyle::Silver),
            "ancient" | "flat" | "retro" | "古钱" | "素面" | "复古" => Some(CoinStyle::Ancient),
            "dan" | "cinnabar" | "zhusha" | "朱砂" | "朱砂红" => Some(CoinStyle::Cinnabar),
            _ => None,
        }
    }

    fn alt_index(self) -> Option<usize> {
        match self {
            CoinStyle::Silver => None,
            CoinStyle::Ancient => Some(0),
            CoinStyle::Cinnabar => Some(1),
        }
    }
}

/// 替换用的一套素材（正、背各一张，自带贴图 id）
pub struct AltSet {
    front: &'static [u8],
    back: &'static [u8],
    front_id: &'static str,
    back_id: &'static str,
}

/// 一枚铜钱的皮：银币那套是主素材，古钱、朱砂各带一套整副替换。
pub struct CoinSkin {
    pub id: &'static str,
    pub label: &'static str,
    front: Option<&'static [u8]>,
    back: Option<&'static [u8]>,
    /// [古钱, 朱砂]，没有就退回银币
    alt: [Option<AltSet>; 2],
}

impl CoinSkin {
    fn alt_of(&self, style: CoinStyle) -> Option<&AltSet> {
        style.alt_index().and_then(|i| self.alt[i].as_ref())
    }

    /// 缩略图用哪张图
    fn thumb(&self, style: CoinStyle) -> Option<(&'static str, &'static [u8])> {
        if let Some(a) = self.alt_of(style) {
            return Some((a.front_id, a.front));
        }
        self.front.map(|f| (self.id, f))
    }

    /// 这一面该用哪张图
    fn image(&self, face: u8, style: CoinStyle) -> Option<(&'static str, &'static [u8], bool)> {
        if let Some(a) = self.alt_of(style) {
            return Some(if face == 1 {
                (a.front_id, a.front, false)
            } else {
                (a.back_id, a.back, false)
            });
        }
        let front = self.front?;
        match (face, self.back) {
            (1, _) => Some((self.id, front, false)),
            (_, Some(b)) => Some((self.back_id(), b, false)),
            // 没背面图：正面压暗当背，观感上仍是同一副钱
            (_, None) => Some((self.id, front, true)),
        }
    }

    fn back_id(&self) -> &'static str {
        match self.id {
            "taiping" => "taiping_back",
            "banliang" => "banliang_back",
            "wuzhu" => "wuzhu_back",
            "kaiyuan" => "kaiyuan_back",
            "songyuan" => "songyuan_back",
            "yongle" => "yongle_back",
            _ => "songyuan_back",
        }
    }
}

/// 可选的钱皮。素面是自己画的，其余用图；五帝钱各带「古钱」「朱砂」两套整副替换素材。
pub const SKINS: [CoinSkin; 7] = [
    CoinSkin {
        id: "su",
        label: "素面",
        front: None,
        back: None,
        alt: [None, None],
    },

    CoinSkin {
        id: "banliang",
        label: "秦半两",
        front: Some(include_bytes!("../assets/coins/banliang.png")),
        back: Some(include_bytes!("../assets/coins/banliang_back.png")),
        alt: [Some(AltSet { front: include_bytes!("../assets/coins/fd_banliang.png"), back: include_bytes!("../assets/coins/fd_banliang_back.png"), front_id: "fd_banliang", back_id: "fd_banliang_back" }), Some(AltSet { front: include_bytes!("../assets/coins/dan_banliang.png"), back: include_bytes!("../assets/coins/dan_banliang_back.png"), front_id: "dan_banliang", back_id: "dan_banliang_back" })],
    },

    CoinSkin {
        id: "wuzhu",
        label: "汉五铢",
        front: Some(include_bytes!("../assets/coins/wuzhu.png")),
        back: Some(include_bytes!("../assets/coins/wuzhu_back.png")),
        alt: [Some(AltSet { front: include_bytes!("../assets/coins/fd_wuzhu.png"), back: include_bytes!("../assets/coins/fd_wuzhu_back.png"), front_id: "fd_wuzhu", back_id: "fd_wuzhu_back" }), Some(AltSet { front: include_bytes!("../assets/coins/dan_wuzhu.png"), back: include_bytes!("../assets/coins/dan_wuzhu_back.png"), front_id: "dan_wuzhu", back_id: "dan_wuzhu_back" })],
    },

    CoinSkin {
        id: "kaiyuan",
        label: "开元通宝",
        front: Some(include_bytes!("../assets/coins/kaiyuan.png")),
        back: Some(include_bytes!("../assets/coins/kaiyuan_back.png")),
        alt: [Some(AltSet { front: include_bytes!("../assets/coins/fd_kaiyuan.png"), back: include_bytes!("../assets/coins/fd_kaiyuan_back.png"), front_id: "fd_kaiyuan", back_id: "fd_kaiyuan_back" }), Some(AltSet { front: include_bytes!("../assets/coins/dan_kaiyuan.png"), back: include_bytes!("../assets/coins/dan_kaiyuan_back.png"), front_id: "dan_kaiyuan", back_id: "dan_kaiyuan_back" })],
    },

    CoinSkin {
        id: "songyuan",
        label: "宋元通宝",
        front: Some(include_bytes!("../assets/coins/songyuan.png")),
        back: Some(include_bytes!("../assets/coins/songyuan_back.png")),
        alt: [Some(AltSet { front: include_bytes!("../assets/coins/fd_songyuan.png"), back: include_bytes!("../assets/coins/fd_songyuan_back.png"), front_id: "fd_songyuan", back_id: "fd_songyuan_back" }), Some(AltSet { front: include_bytes!("../assets/coins/dan_songyuan.png"), back: include_bytes!("../assets/coins/dan_songyuan_back.png"), front_id: "dan_songyuan", back_id: "dan_songyuan_back" })],
    },

    CoinSkin {
        id: "yongle",
        label: "永乐通宝",
        front: Some(include_bytes!("../assets/coins/yongle.png")),
        back: Some(include_bytes!("../assets/coins/yongle_back.png")),
        alt: [Some(AltSet { front: include_bytes!("../assets/coins/fd_yongle.png"), back: include_bytes!("../assets/coins/fd_yongle_back.png"), front_id: "fd_yongle", back_id: "fd_yongle_back" }), Some(AltSet { front: include_bytes!("../assets/coins/dan_yongle.png"), back: include_bytes!("../assets/coins/dan_yongle_back.png"), front_id: "dan_yongle", back_id: "dan_yongle_back" })],
    },

    CoinSkin {
        id: "taiping",
        label: "太平天国",
        front: Some(include_bytes!("../assets/coins/taiping_front.png")),
        back: Some(include_bytes!("../assets/coins/taiping_back.png")),
        alt: [None, None],
    },

];

/// 配色与钱样联动：鼠尾草绿↔银币、雾蓝岩灰↔古钱、深紫霓虹↔朱砂
pub fn style_for_palette(pal: &str) -> Option<CoinStyle> {
    match pal {
        "shuweicao" => Some(CoinStyle::Silver),
        "wulan" => Some(CoinStyle::Ancient),
        "shenzi" => Some(CoinStyle::Cinnabar),
        _ => None,
    }
}

/// 反过来的联动：这副钱样配哪套配色
pub fn palette_for_style(style: CoinStyle) -> Option<&'static str> {
    match style {
        CoinStyle::Silver => Some("shuweicao"),
        CoinStyle::Ancient => Some("wulan"),
        CoinStyle::Cinnabar => Some("shenzi"),
    }
}

/// 钱制：整副同一种钱 / 大五帝钱（每位一枚不同年代的方孔钱）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoinSet {
    Same,
    Dadi,
}

impl CoinSet {
    pub const ALL: [CoinSet; 2] = [CoinSet::Dadi, CoinSet::Same];

    pub fn id(self) -> &'static str {
        match self {
            CoinSet::Same => "same",
            CoinSet::Dadi => "dadi",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoinSet::Same => "整副",
            CoinSet::Dadi => "大五帝",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "same" | "one" => Some(CoinSet::Same),
            "dadi" | "five" => Some(CoinSet::Dadi),
            _ => None,
        }
    }
}

/// 这一课能挑哪几副钱（SKINS 下标）：金钱卦六种，观音灵课五种。
pub fn skins_for(kind: CoinKind) -> &'static [usize] {
    match kind {
        // 秦半两、汉五铢、开元通宝、宋元通宝、永乐通宝、太平通宝
        CoinKind::Jin => &[1, 2, 3, 4, 5, 6],
        // 秦半两、汉五铢、开元通宝、宋元通宝、永乐通宝、太平天国
        CoinKind::Ling => &[1, 2, 3, 4, 5, 6],
    }
}

impl CoinSkin {
    pub fn parse(s: &str) -> Option<usize> {
        SKINS.iter().position(|k| k.id == s.trim())
    }
}

/// 大五帝按位配的钱（金钱卦初→上六枚，灵课金→土五枚）
pub fn dadi_for(kind: CoinKind) -> &'static [usize] {
    match kind {
        CoinKind::Jin => &[1, 2, 3, 4, 5, 6],
        CoinKind::Ling => &[1, 2, 3, 4, 5],
    }
}

/// 第 i 枚钱实际用哪副皮：大五帝按位排，整副就一律 skin
pub fn skin_at(kind: CoinKind, set: CoinSet, skin: usize, i: usize) -> usize {
    match set {
        CoinSet::Dadi => *dadi_for(kind).get(i).unwrap_or(&skin),
        CoinSet::Same => skin,
    }
}

/// 大五帝这一课每位配什么钱，给界面写说明用
pub fn dadi_caption(kind: CoinKind) -> String {
    let pos: [&str; 6] = match kind {
        CoinKind::Jin => ["初", "二", "三", "四", "五", "上"],
        CoinKind::Ling => ["金", "木", "水", "火", "土", ""],
    };
    dadi_for(kind)
        .iter()
        .enumerate()
        .map(|(i, &k)| format!("{} {}", pos[i], SKINS[k].label))
        .collect::<Vec<_>>()
        .join(" · ")
}

thread_local! {
    /// 贴图只解码一次，按 id 缓存；纹理句柄要一直活着
    static COIN_TEX: std::cell::RefCell<std::collections::HashMap<&'static str, egui::TextureHandle>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn coin_tex(ctx: &egui::Context, id: &'static str, bytes: &'static [u8]) -> Option<egui::TextureHandle> {
    if let Some(t) = COIN_TEX.with(|m| m.borrow().get(id).cloned()) {
        return Some(t);
    }
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        img.as_raw(),
    );
    let t = ctx.load_texture(id, color, egui::TextureOptions::LINEAR);
    COIN_TEX.with(|m| m.borrow_mut().insert(id, t.clone()));
    Some(t)
}

/// 铜钱卦的状态
pub struct CoinState {
    pub kind: CoinKind,
    /// 用哪副钱皮（SKINS 下标）
    pub skin: usize,
    /// 素材风格：银币／古钱／朱砂
    pub style: CoinStyle,
    /// 钱制：整副同一种 / 大五帝
    pub set: CoinSet,
    /// 详解窗（卦辞/典故/象曰）
    pub detail: bool,
    /// 已落定的字背：1＝钱文面（阳/字），0＝背面
    pub faces: Option<Vec<u8>>,
    /// 这一掷的起始时刻，None 表示没在转
    pub t0: Option<f64>,
    /// 已定好、等动画跑完才揭晓的结果
    pending: Option<Vec<u8>>,
    /// 「一览」窗口开着没
    pub wall: bool,
    pub wall_seq: u32,
}

impl Default for CoinState {
    fn default() -> Self {
        Self {
            kind: CoinKind::Jin,
            skin: 1,
            style: CoinStyle::Silver,
            set: CoinSet::Dadi,
            detail: false,
            faces: None,
            t0: None,
            pending: None,
            wall: false,
            wall_seq: 0,
        }
    }
}

impl CoinState {
    pub fn rolling(&self, now: f64) -> bool {
        matches!(self.t0, Some(t) if now - t < spin_secs())
    }

    /// 开始一掷
    pub fn start(&mut self, now: f64) {
        if self.t0.is_some() {
            return;
        }
        let n = self.kind.coins();
        let mut faces = rand_bits(n);
        // 六枚钱全同是正经卦（乾/坤），不躲；但连着两次一样就换一手，免得像没反应
        if self.faces.as_deref() == Some(faces.as_slice()) {
            faces = rand_bits(n);
        }
        self.pending = Some(faces);
        self.t0 = Some(now);
        self.faces = None;
    }

    /// 动画跑完，把结果落到 faces
    pub fn settle(&mut self, now: f64) -> bool {
        match self.t0 {
            Some(t) if now - t >= spin_secs() => {
                self.faces = self.pending.take();
                self.t0 = None;
                true
            }
            _ => false,
        }
    }

    pub fn switch(&mut self, kind: CoinKind) {
        if self.kind != kind {
            self.kind = kind;
            let list = skins_for(kind);
            if !list.contains(&self.skin) {
                self.skin = list[0];
            }
            self.faces = None;
            self.pending = None;
            self.t0 = None;
        }
    }
}

/// 换个卦的谱。用时间纳秒打散，够随机，也不引依赖。
fn rand_bits(n: usize) -> Vec<u8> {
    let mut s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
        | 1;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s & 1) as u8
        })
        .collect()
}

/// 铜钱卦卡的身：返回 true 表示这一下点了「摇卦」
pub fn coin_body(ui: &mut egui::Ui, th: &Theme, st: &mut CoinState, now: f64) {
    // 开画之前先量宽度：这页有长小字和六枚钱，等画完再问 available_width
    // 已经被撑大的父级带跑了（会报成 600+，弹窗就按宽屏 740 排出去）。
    let body_w = ui.available_width();
    if st.settle(now) {
        ui.ctx().request_repaint();
    }
    let rolling = st.rolling(now);
    if rolling || st.t0.is_some() {
        ui.ctx().request_repaint();
    }
    let phase = st.t0.map(|t| ((now - t) / SPIN_SECS).clamp(0.0, 1.0) as f32);

    // ── 头：小铜钱 + 标题 + 摇卦 + 课别；窄屏换行，右上提示省掉
    let narrow = fulu_ui::narrow(ui);
    fulu_ui::row(ui, narrow, |ui| {
        ui.spacing_mut().item_spacing.x = if narrow { 5.0 } else { 8.0 };
        draw_coin_pair(ui, th);
        ui.add_space(4.0);
        widgets::section(ui, th, "铜钱卦");
        ui.add_space(8.0);
        let label = if rolling { "摇动中…" } else { "摇卦" };
        if solid(ui, th, label).clicked() && !rolling {
            st.start(now);
        }
        if narrow {
            if widgets::chip(ui, th, "一览", st.wall).clicked() {
                st.wall = true;
                st.wall_seq = st.wall_seq.wrapping_add(1);
            }
        }
        for k in CoinKind::ALL {
            let lab = if narrow { k.label_short() } else { k.label() };
            if widgets::chip(ui, th, lab, st.kind == k).clicked() {
                st.switch(k);
            }
        }
        if !narrow {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::chip(ui, th, "一览", st.wall).clicked() {
                    st.wall = true;
                    st.wall_seq = st.wall_seq.wrapping_add(1);
                }
                widgets::hint(ui, th, st.kind.hint());
            });
        }
    });
    // ── 钱制 / 钱皮（窄屏两行都允许换行：钱制一行、钱皮点+风格再一行）
    ui.add_space(4.0);
    fulu_ui::row(ui, narrow, |ui| {
        widgets::hint(ui, th, "铜钱");
        for cs in CoinSet::ALL {
            if widgets::chip(ui, th, cs.label(), st.set == cs).clicked() {
                st.set = cs;
            }
        }
        ui.add_space(4.0);
        if st.set == CoinSet::Dadi {
            widgets::hint(ui, th, "每位一枚不同年代方孔钱");
        }
        for &i in skins_for(st.kind).iter().filter(|_| st.set == CoinSet::Same) {
            let k = &SKINS[i];
            let on = st.skin == i;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::click());
            let c = rect.center();
            let d = if on { 29.0 } else { 25.0 };
            ui.painter()
                .circle_filled(c, d * 0.5 + 2.5, util::alpha(th.text_weak, 24));
            if let Some(tex) = k.thumb(st.style).and_then(|(id, b)| coin_tex(ui.ctx(), id, b)) {
                ui.painter().image(
                    tex.id(),
                    egui::Rect::from_center_size(c, Vec2::splat(d)),
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                draw_coin(ui.painter(), c, d * 0.5, 1, th, 1.0, false, None, k, CoinStyle::Silver, ui.ctx());
            }
            if on {
                ui.painter()
                    .circle_stroke(c, d * 0.5 + 1.6, egui::Stroke::new(1.5_f32, th.primary));
            } else if resp.hovered() {
                ui.painter()
                    .circle_stroke(c, d * 0.5 + 1.6, egui::Stroke::new(1.0_f32, util::alpha(th.primary, 90)));
            }
            if resp.clicked() {
                st.skin = i;
            }
            resp.on_hover_text(k.label);
        }
        if st.set == CoinSet::Same && !narrow {
            ui.add_space(5.0);
            widgets::hint(ui, th, SKINS[st.skin.min(SKINS.len() - 1)].label);
        }
    });
    if narrow && st.set == CoinSet::Same {
        widgets::hint(ui, th, SKINS[st.skin.min(SKINS.len() - 1)].label);
    }
    fulu_ui::row(ui, narrow, |ui| {
        ui.spacing_mut().item_spacing.x = if narrow { 5.0 } else { 8.0 };
        ui.add_space(10.0);
        widgets::hint(ui, th, "风格");
        for sty in CoinStyle::ALL {
            if widgets::chip(ui, th, sty.label(), st.style == sty).clicked() {
                st.style = sty;
            }
        }
    });
    if st.set == CoinSet::Dadi {
        ui.add_space(2.0);
        let cap = dadi_caption(st.kind);
        if narrow {
            // 大五帝那句「初秦半两·二汉五铢…」很长，窄屏必须让它折行，
            // 否则会把整个滚动区撑宽（后面的钱就偏到右边、末枚被裁掉）
            ui.add(
                egui::Label::new(RichText::new(cap).size(th.fs_small).color(th.text_weak))
                    .wrap(),
            );
        } else {
            ui.horizontal(|ui| {
                ui.add_space(2.0);
                widgets::hint(ui, th, &cap);
            });
        }
    }
    ui.add_space(6.0);

    // ── 铜钱
    let n = st.kind.coins();
    let (r, gap) = if narrow { (21.0, 8.0) } else { (28.0, 16.0) };
    let strip_w = n as f32 * (r * 2.0) + (n as f32 - 1.0) * gap;
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), r * 2.0 + 34.0),
        egui::Sense::hover(),
    );
    let p = ui.painter();
    let left = rect.center().x - strip_w * 0.5;
    for i in 0..n {
        let cx = left + r + i as f32 * (r * 2.0 + gap);
        // 转的时候：横向压扁＋上下跳，字背快速翻
        let (sx, lift, face) = match phase {
            Some(t) if rolling => {
                let a = t * std::f32::consts::TAU * 5.0 + i as f32 * 0.9;
                let sink = 1.0 - t;
                (
                    a.cos().abs().max(0.10),
                    (t * std::f32::consts::TAU * 2.2 + i as f32).sin().abs() * -12.0 * sink,
                    if a.sin() >= 0.0 { 1 } else { 0 },
                )
            }
            Some(_) => (1.0, 0.0, st.pending.as_ref().map(|f| f[i]).unwrap_or(0)),
            // 出结果后按卦面翻开；还没摇就一律露字面，认得出是哪副钱
            None => (1.0, 0.0, st.faces.as_ref().map(|f| f[i]).unwrap_or(1)),
        };
        let c = egui::pos2(cx, rect.center().y + lift);
        // 灵课的字面写本位五行，金钱卦的字面写「五铢」
        let glyph = match st.kind {
            CoinKind::Ling => Some(EL[i]),
            CoinKind::Jin => None,
        };
        draw_coin(
            p,
            c,
            r,
            face,
            th,
            sx,
            st.faces.is_none() && !rolling,
            glyph,
            &SKINS[skin_at(st.kind, st.set, st.skin, i)],
            st.style,
            ui.ctx(),
        );
        // 钱下注一位：金钱卦标初/二/三/四/五/上，灵课标金木水火土
        let cap = match st.kind {
            CoinKind::Jin => ["初", "二", "三", "四", "五", "上"][i].to_string(),
            CoinKind::Ling => EL[i].to_string(),
        };
        p.text(
            egui::pos2(cx, rect.bottom() - 12.0),
            egui::Align2::CENTER_CENTER,
            cap,
            egui::FontId::proportional(th.fs_small - 1.0),
            th.text_weak,
        );
    }
    ui.add_space(2.0);

    // ── 结果
    let settled = st.faces.clone();
    match settled {
        None => {
            ui.vertical_centered(|ui| {
                let msg = if rolling {
                    "铜钱在转，心里想着要问的事…"
                } else {
                    "点「摇卦」掷一次铜钱，问一事只问一卦"
                };
                ui.label(RichText::new(msg).size(th.fs_small).color(th.text_weak));
            });
        }
        Some(faces) => {
            if rolling {
                return;
            }
            ui.add_space(6.0);
            match st.kind {
                CoinKind::Jin => {
                    if let Some(j) = coin_data::jin_by_coins(&faces) {
                        jin_card(ui, th, j, &faces, st);
                    }
                }
                CoinKind::Ling => {
                    if let Some(l) = coin_data::ling_by_coins(&faces) {
                        ling_card(ui, th, l, &faces);
                    }
                }
            }
        }
    }

    // 弹窗宽度按开画前量到的可用宽算（逻辑点）。安卓上 screen_rect 报的是整屏，
    // 用定宽（740/660）会让窗口横着跑出屏幕、两侧列被裁。
    wall_window(ui.ctx(), th, st, body_w);
    detail_window(ui.ctx(), th, st, body_w);
}

/// 金钱卦的结果
fn jin_card(ui: &mut egui::Ui, th: &Theme, j: &'static Jin, faces: &[u8], st: &mut CoinState) {
    ui.horizontal(|ui| {
        draw_gua(ui, th, &j.lines);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("第 {} 卦", j.no))
                        .size(th.fs_title)
                        .color(th.text)
                        .strong(),
                );
                ui.add_space(4.0);
                widgets::badge(ui, th, j.grade);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(j.name)
                        .size(th.fs_head)
                        .color(th.primary)
                        .strong(),
                );
            });
            ui.add_space(2.0);
            let meta = [j.label, j.virtue]
                .iter()
                .filter(|s| !s.trim().is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · ");
            if !meta.is_empty() {
                ui.label(RichText::new(meta).size(th.fs_small).color(th.text_dim));
            }
            if !j.alias.trim().is_empty() {
                ui.label(
                    RichText::new(format!("原书别名 · {}", j.alias))
                        .size(th.fs_small)
                        .color(th.text_weak),
                );
            }
            let pattern = faces
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    format!(
                        "{}{}",
                        ["初", "二", "三", "四", "五", "上"][i],
                        if *v == 1 { "阳" } else { "阴" }
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            ui.label(
                RichText::new(pattern)
                    .size(th.fs_small)
                    .color(th.text_weak),
            );
        });
    });
    ui.add_space(8.0);

    poem_block(ui, th, j.poem);
    ui.add_space(8.0);

    if !j.duan.trim().is_empty() {
        section_text(ui, th, "断曰", j.duan);
    }
    // 卦辞/典故/象曰加起来比一屏还长，收到「详解」窗里，卡面不再被截断
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        if solid(ui, th, "详解 · 卦辞 典故 象曰").clicked() {
            st.detail = true;
        }
        widgets::hint(
            ui,
            th,
            "卦辞取自 hhym/qiantong 六十四卦金钱课；掷钱落卦，问事以原书为准。",
        );
    });
}

/// 观音灵课的结果
fn ling_card(ui: &mut egui::Ui, th: &Theme, l: &'static Ling, faces: &[u8]) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l.label)
                        .size(th.fs_title)
                        .color(th.text)
                        .strong(),
                );
                ui.add_space(4.0);
                widgets::badge(ui, th, l.grade);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(l.name)
                        .size(th.fs_head)
                        .color(th.primary)
                        .strong(),
                );
            });
            ui.add_space(4.0);
            // 五枚钱的字背谱：字面标本位名，背面记「○」；等宽小牌，五格对齐
            ui.horizontal(|ui| {
                for (i, f) in faces.iter().enumerate() {
                    let on = *f == 1;
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(26.0, 22.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(
                        rect,
                        egui::CornerRadius::same(6),
                        if on { th.tint(40) } else { th.panel },
                    );
                    p.rect_stroke(
                        rect,
                        egui::CornerRadius::same(6),
                        egui::Stroke::new(1.0_f32, if on { th.glow_line() } else { th.line }),
                        egui::StrokeKind::Inside,
                    );
                    p.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        if on { EL[i].to_string() } else { "○".to_string() },
                        egui::FontId::proportional(th.fs_small),
                        if on { th.primary } else { th.text_weak },
                    );
                    ui.add_space(4.0);
                }
            });
        });
    });
    ui.add_space(8.0);

    poem_block(ui, th, l.poem);
    ui.add_space(8.0);

    if !l.judge.trim().is_empty() {
        section_text(ui, th, "断曰", l.judge);
    }
    ui.add_space(2.0);
    widgets::hint(
        ui,
        th,
        "课文取自 hhym/qiantong《观世音菩萨感应灵课》离线本；抽课问事，以原谱为准。",
    );
}

/// 签诗那样的居中方块
fn poem_block(ui: &mut egui::Ui, th: &Theme, lines: &[&'static str]) {
    if lines.is_empty() {
        return;
    }
    let body = th.fs_body + 2.0;
    let line_h = body * 1.55;
    let pad = 12.0;
    let w = ui.available_width();
    let h = pad * 2.0 + lines.len() as f32 * line_h - (line_h - body);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::CornerRadius::same(10), th.tint(38));
    p.rect_stroke(
        rect,
        egui::CornerRadius::same(10),
        egui::Stroke::new(1.0_f32, th.glow_line()),
        egui::StrokeKind::Inside,
    );
    for (k, l) in lines.iter().enumerate() {
        p.text(
            egui::pos2(rect.center().x, rect.top() + pad + k as f32 * line_h),
            egui::Align2::CENTER_TOP,
            *l,
            egui::FontId::proportional(body),
            th.primary,
        );
    }
}

fn section_text(ui: &mut egui::Ui, th: &Theme, title: &str, body: &str) {
    widgets::section(ui, th, title);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.add(egui::Label::new(RichText::new(body).size(th.fs_small).color(th.text_dim)).wrap());
    });
    ui.add_space(4.0);
}

/// 六爻图：自上爻往上爻排，阳爻一整条、阴爻断成两截
fn draw_gua(ui: &mut egui::Ui, th: &Theme, lines: &[u8; 6]) {
    let w = 74.0;
    let bar_h = 8.0;
    let gap = 5.0;
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(w, 6.0 * bar_h + 5.0 * gap),
        egui::Sense::hover(),
    );
    let p = ui.painter();
    // lines[0] 是初爻，画的时候上爻在最上面
    for (i, v) in lines.iter().rev().enumerate() {
        let y = rect.top() + i as f32 * (bar_h + gap);
        if *v == 1 {
            p.rect_filled(
                egui::Rect::from_min_size(egui::pos2(rect.left(), y), Vec2::new(w, bar_h)),
                egui::CornerRadius::same(2),
                th.primary,
            );
        } else {
            let seg = (w - 10.0) * 0.5;
            for k in 0..2 {
                let x = rect.left() + k as f32 * (seg + 10.0);
                p.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(x, y), Vec2::new(seg, bar_h)),
                    egui::CornerRadius::same(2),
                    th.primary,
                );
            }
        }
    }
}

/// 头里那枚小铜钱（两枚叠着）
fn draw_coin_pair(ui: &mut egui::Ui, th: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), egui::Sense::hover());
    let p = ui.painter();
    let skin = &SKINS[0];
    draw_coin(
        p,
        egui::pos2(rect.left() + 12.0, rect.center().y + 3.0),
        10.5,
        0,
        th,
        1.0,
        false,
        None,
        skin,
        CoinStyle::Silver,
        ui.ctx(),
    );
    draw_coin(
        p,
        egui::pos2(rect.left() + 22.0, rect.center().y - 3.0),
        10.5,
        1,
        th,
        1.0,
        false,
        None,
        skin,
        CoinStyle::Silver,
        ui.ctx(),
    );
}

/// 画一枚方孔钱。`sx` 是横向压扁系数（转钱用），`dim` 时颜色退一档，
/// `glyph` 有值时字面在上首写这个字（灵课记五行本位），否则写「五」「铢」。
#[allow(clippy::too_many_arguments)]
fn draw_coin(
    p: &egui::Painter,
    c: egui::Pos2,
    r: f32,
    face: u8,
    th: &Theme,
    sx: f32,
    dim: bool,
    glyph: Option<char>,
    skin: &'static CoinSkin,
    style: CoinStyle,
    ctx: &egui::Context,
) {
    let light = util::is_light(th.card);
    // 铜色固定，不跟配色板走：钱就该是铜的
    let (bronze, bronze_dark, ink) = if light {
        (
            Color32::from_rgb(214, 172, 106),
            Color32::from_rgb(158, 118, 62),
            Color32::from_rgb(88, 60, 24),
        )
    } else {
        (
            Color32::from_rgb(176, 138, 82),
            Color32::from_rgb(122, 92, 50),
            Color32::from_rgb(52, 36, 16),
        )
    };
    let base = if face == 1 { bronze } else { bronze_dark };
    let base = if dim {
        util::mix(base, th.card, 0.35)
    } else {
        base
    };
    // 字面亮一点、背面沉一点
    let base = if face == 1 {
        util::mix(base, Color32::WHITE, 0.10)
    } else {
        util::mix(base, Color32::BLACK, 0.06)
    };
    let sx = sx.clamp(0.08, 1.0);

    // 有图的钱皮就直接贴图，阴影照样先落地
    if let Some((id, bytes, is_back_of_front)) = skin.image(face, style) {
        if let Some(tex) = coin_tex(ctx, id, bytes) {
            p.add(egui::Shape::ellipse_filled(
                egui::pos2(c.x, c.y + r * 0.82),
                Vec2::new(r * sx * 0.86, r * 0.20),
                util::alpha(Color32::BLACK, if light { 26 } else { 60 }),
            ));
            let mut tint = if is_back_of_front {
                // 没有背面图，就把正面压暗当背
                Color32::from_rgb(138, 132, 120)
            } else if face == 1 {
                Color32::WHITE
            } else {
                // 背面图本身是深色包浆，素材里已按字面校正亮度，这里不再压暗
                Color32::WHITE
            };
            if dim {
                // 还没摇：正面浅浅留影，别留一团黑
                tint = util::alpha(Color32::WHITE, 150);
            }
            let rect = egui::Rect::from_center_size(
                c,
                Vec2::new(r * 2.0 * sx.clamp(0.08, 1.0), r * 2.0),
            );
            p.image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
            return;
        }
    }

    // 落地阴影
    p.add(egui::Shape::ellipse_filled(
        egui::pos2(c.x, c.y + r * 0.82),
        Vec2::new(r * sx * 0.86, r * 0.20),
        util::alpha(Color32::BLACK, if light { 26 } else { 60 }),
    ));
    // 钱身 + 外郭 + 内圈
    p.add(egui::Shape::ellipse_filled(c, Vec2::new(r * sx, r), base));
    p.add(egui::Shape::ellipse_stroke(
        c,
        Vec2::new(r * sx * 0.90, r * 0.90),
        egui::Stroke::new(r * 0.09, util::alpha(ink, 52)),
    ));
    p.add(egui::Shape::ellipse_stroke(
        c,
        Vec2::new(r * sx * 0.70, r * 0.70),
        egui::Stroke::new(r * 0.03, util::alpha(ink, 34)),
    ));

    // 方穿
    let hole = r * 0.31;
    let hole_rect = egui::Rect::from_center_size(c, Vec2::new(hole * 2.0 * sx, hole * 2.0));
    p.rect_filled(hole_rect, egui::CornerRadius::same(1), th.card);
    p.rect_stroke(
        hole_rect,
        egui::CornerRadius::same(1),
        egui::Stroke::new(1.4_f32, util::alpha(ink, 96)),
        egui::StrokeKind::Inside,
    );

    let legible = r * sx > 13.0;
    if !legible {
        // 侧过去成了一片铜，就只留个亮边
        p.add(egui::Shape::ellipse_stroke(
            c,
            Vec2::new(r * sx * 0.5, r * 0.5),
            egui::Stroke::new(1.0_f32, util::alpha(Color32::WHITE, 40)),
        ));
        return;
    }

    if face == 1 {
        match glyph {
            // 灵课：字面在上首写本位五行
            Some(g) => {
                p.text(
                    egui::pos2(c.x, c.y - r * 0.44),
                    egui::Align2::CENTER_CENTER,
                    g,
                    egui::FontId::proportional(r * 0.56),
                    util::alpha(ink, 225),
                );
            }
            // 金钱卦：「五」在左、「铢」在右
            None => {
                let fs = r * 0.52;
                for (dx, ch) in [(-1.0_f32, "五"), (1.0, "铢")] {
                    let x = c.x + dx * (hole + r * 0.24) * sx;
                    p.text(
                        egui::pos2(x, c.y),
                        egui::Align2::CENTER_CENTER,
                        ch,
                        egui::FontId::proportional(fs),
                        util::alpha(ink, 225),
                    );
                }
            }
        }
    } else {
        // 背面：穿两侧各一道短纹
        for dx in [-1.0_f32, 1.0] {
            let x = c.x + dx * (hole + r * 0.26) * sx;
            p.line_segment(
                [
                    egui::pos2(x, c.y - r * 0.26),
                    egui::pos2(x, c.y + r * 0.26),
                ],
                egui::Stroke::new(r * 0.09, util::alpha(ink, 130)),
            );
        }
    }
}

/// 「一览」：六十四卦 / 三十二课全谱，点一个看正文
/// 本卦详解：卦辞 / 典故 / 象曰 太长，单独开窗读
fn detail_window(ctx: &egui::Context, th: &Theme, st: &mut CoinState, avail_w: f32) {
    if !st.detail {
        return;
    }
    let Some(faces) = st.faces.clone() else {
        st.detail = false;
        return;
    };
    let Some(j) = coin_data::jin_by_coins(&faces) else {
        st.detail = false;
        return;
    };
    let mut open = true;
    // 窄屏（360 逻辑点）用整屏宽减边距，别让 660 宽的详解页跑出屏幕
    let narrow = avail_w < 470.0;
    let (w, h) = if narrow {
        (
            (avail_w - 8.0).max(300.0),
            (avail_w * 1.55).clamp(360.0, 558.0),
        )
    } else {
        (660.0, 545.0)
    };
    egui::Window::new(format!("第 {} 卦 {} · 详解", j.no, j.name))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(w, h))
        .frame(
            egui::Frame::new()
                .fill(th.card)
                .stroke(egui::Stroke::new(1.0_f32, th.line))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(10)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("coin_detail", j.no))
                .auto_shrink([false, false])
                .max_height(if narrow { h - 70.0 } else { 482.0 })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        widgets::badge(ui, th, j.grade);
                        ui.label(
                            RichText::new(j.name)
                                .size(th.fs_head)
                                .color(th.primary)
                                .strong(),
                        );
                    });
                    ui.add_space(6.0);
                    poem_block(ui, th, j.poem);
                    ui.add_space(8.0);
                    if !j.duan.trim().is_empty() {
                        section_text(ui, th, "断曰", j.duan);
                    }
                    if !j.yuci.trim().is_empty() {
                        section_text(ui, th, "卦辞", j.yuci);
                    }
                    if !j.dianyu.trim().is_empty() {
                        section_text(ui, th, "典故", j.dianyu);
                    }
                    if !j.gloss.trim().is_empty() {
                        section_text(ui, th, "象曰", j.gloss);
                    }
                    ui.add_space(4.0);
                });
        });
    st.detail = open;
}

fn wall_window(ctx: &egui::Context, th: &Theme, st: &mut CoinState, avail_w: f32) {
    if !st.wall {
        return;
    }
    let mut open = true;
    let kind = st.kind;
    let mut pick: Option<Vec<u8>> = None;
    let title = match kind {
        CoinKind::Jin => "卦象大全 · 六十四卦金钱课",
        CoinKind::Ling => "灵课大全 · 三十二课",
    };
    // 一屏放得下就不滚：按行列数算窗体高度，别留一大片白。
    // 窄屏改两列（灵课也两列），一行塞四条会横着溢出屏幕。
    let narrow = avail_w < 470.0;
    let (cols, row_h) = match (kind, narrow) {
        (CoinKind::Jin, false) => (4usize, 24.0f32),
        (CoinKind::Ling, false) => (3usize, 24.0f32),
        (_, true) => (2usize, 24.0f32),
    };
    let n = match kind {
        CoinKind::Jin => coin_data::JIN.len(),
        CoinKind::Ling => coin_data::LING.len(),
    };
    let rows = (n + cols - 1) / cols;
    let w = if narrow {
        (avail_w - 8.0).max(300.0)
    } else {
        match kind {
            CoinKind::Jin => 740.0,
            CoinKind::Ling => 580.0,
        }
    };
    let h = if narrow {
        (78.0 + rows as f32 * row_h + 64.0)
            .min((avail_w * 1.55).clamp(360.0, 558.0))
    } else {
        78.0 + rows as f32 * row_h + 64.0
    };
    let cur = st.faces.clone();
    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(w, h))
        .frame(
            egui::Frame::new()
                .fill(th.card)
                .stroke(egui::Stroke::new(1.0_f32, th.line))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(10)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("coin_wall", kind.id(), st.wall_seq))
                .auto_shrink([false, false])
                .max_height(h - 104.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match kind {
                        CoinKind::Jin => {
                            egui::Grid::new("coin_wall_jin")
                                .num_columns(cols)
                                .spacing(Vec2::new(8.0, 3.0))
                                .show(ui, |ui| {
                                    for (i, j) in coin_data::JIN.iter().enumerate() {
                                        let label = format!("{:>2}　{}　{}", j.no, j.name, j.grade);
                                        let on = match (&cur, kind) {
                                            (Some(f), CoinKind::Jin) => {
                                                f.as_slice() == j.lines.as_slice()
                                            }
                                            _ => false,
                                        };
                                        if ui.selectable_label(on, label).clicked() {
                                            pick = Some(j.lines.to_vec());
                                        }
                                        // 换行按实际列数，别写死 4：窄屏两列时要两格一换行
                                        if (i + 1) % cols == 0 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        }
                        CoinKind::Ling => {
                            egui::Grid::new("coin_wall_ling")
                                .num_columns(cols)
                                .spacing(Vec2::new(8.0, 3.0))
                                .show(ui, |ui| {
                                    for (i, l) in coin_data::LING.iter().enumerate() {
                                        let label =
                                            format!("{}　{}　{}", l.label, l.name, l.grade);
                                        let on = match (&cur, kind) {
                                            (Some(f), CoinKind::Ling) => f
                                                .iter()
                                                .zip(l.hex.chars())
                                                .all(|(v, c)| *v == if c == '○' { 0 } else { 1 }),
                                            _ => false,
                                        };
                                        if ui.selectable_label(on, label).clicked() {
                                            let faces: Vec<u8> = l
                                                .hex
                                                .chars()
                                                .map(|c| if c == '○' { 0 } else { 1 })
                                                .collect();
                                            pick = Some(faces);
                                        }
                                        if (i + 1) % cols == 0 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(if kind == CoinKind::Jin {
                            "点一卦看课诗、卦辞与断语；自己摇出来的卦以掷钱为准。"
                        } else {
                            "点一课看课诗与断曰；自己摇出来的课以掷钱为准。"
                        })
                        .size(th.fs_small)
                        .color(th.text_weak),
                    );
                });
        });
    let picked = pick.is_some();
    if let Some(f) = pick {
        st.faces = Some(f);
        st.t0 = None;
        st.pending = None;
        st.wall = false;
    }
    if !open || picked {
        st.wall = false;
    }
}

/// 主色实心按钮（跟签筒那个「抽签」一致）
fn solid(ui: &mut egui::Ui, th: &Theme, text: &str) -> egui::Response {
    let r = egui::Frame::new()
        .fill(th.primary)
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(th.fs_small)
                    .color(util::readable(th.card, th.primary))
                    .strong(),
            );
        })
        .response;
    r.interact(egui::Sense::click())
}

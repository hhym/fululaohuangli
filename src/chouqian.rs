//! 抽签：六十一栏 · 6183 支灵签
//!
//! 签筒完全离线，签谱随程序打包（assets/chouqian.tsv，61 栏 6183 支）。
//! 抽签只用系统时间做种子，不联网、不上报。

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use egui::{CornerRadius, RichText, ScrollArea, Stroke, vec2};

use crate::theme as th;

/// 打包进二进制的签谱：#cats 行 + 每支签一行
const RAW: &str = include_str!("../assets/chouqian.tsv");

#[derive(Clone, Default)]
pub struct Slip {
    pub no: u32,
    pub luck: String,
    pub head: String,
    pub poem: String,
    pub items: Vec<(String, String)>,
}

pub struct Bucket {
    pub name: String,
    pub slips: Vec<Slip>,
}

fn data() -> &'static Vec<Bucket> {
    static D: OnceLock<Vec<Bucket>> = OnceLock::new();
    D.get_or_init(parse)
}

fn parse() -> Vec<Bucket> {
    let mut cats: Vec<String> = Vec::new();
    let mut out: Vec<Bucket> = Vec::new();
    for (i, line) in RAW.lines().enumerate() {
        if i == 0 {
            let mut it = line.split('\t');
            let _ = it.next(); // #cats
            cats = it.map(|s| s.trim().to_owned()).collect();
            out = cats
                .iter()
                .map(|n| Bucket {
                    name: n.clone(),
                    slips: Vec::new(),
                })
                .collect();
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let cat: usize = f[0].parse().unwrap_or(0);
        let Some(b) = out.get_mut(cat) else { continue };
        let items = if f.len() > 5 && !f[5].is_empty() {
            f[5]
                .split('\u{1e}')
                .filter_map(|kv| {
                    let mut p = kv.splitn(2, '\u{1f}');
                    let k = p.next()?.trim();
                    let v = p.next().unwrap_or("").trim();
                    if k.is_empty() || v.is_empty() {
                        None
                    } else {
                        Some((k.to_owned(), v.to_owned()))
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        b.slips.push(Slip {
            no: f[1].parse().unwrap_or(0),
            luck: f[2].trim().to_owned(),
            head: f[3].trim().to_owned(),
            poem: f[4].trim().to_owned(),
            items,
        });
    }
    out
}

/// 栏目数与签数（自检用）
pub fn stats() -> (usize, usize) {
    let d = data();
    (d.len(), d.iter().map(|b| b.slips.len()).sum())
}

/// 按栏目名查下标（供命令行指定签筒）
pub fn index_of(name: &str) -> Option<usize> {
    let n = name.trim().trim_start_matches("--qian=").trim_end_matches("灵签");
    data().iter().position(|b| b.name.trim_end_matches("灵签") == n || b.name == name.trim())
}

/// 命令行自检文本：各栏签数 + 抽样
pub fn check_text() -> String {
    let d = data();
    let mut out = format!("签谱：{} 栏，{} 支\n", d.len(), stats().1);
    for b in d {
        out.push_str(&format!("  {:<12} {:>5}\n", b.name, b.slips.len()));
    }
    for (_, b) in d.iter().enumerate().filter(|(i, _)| *i % 12 == 0) {
        if let Some(s) = b.slips.first() {
            out.push_str(&format!(
                "\n[{}] 第{}签 {} {}\n  诗：{}\n  分项：{}\n",
                b.name,
                s.no,
                s.luck,
                s.head,
                s.poem,
                s.items.iter().take(4).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" / ")
            ));
        }
    }
    out
}

fn next_rand(s: &mut u64) -> u64 {
    // xorshift64*，够随机也够小
    let mut x = *s;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *s = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn new_seed() -> u64 {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    n ^ (std::process::id() as u64) << 32 | 1
}

pub struct QianState {
    pub cat: usize,
    pub cur: Option<Slip>,
    pub revealed_at: f64,
    seed: u64,
    /// 分项是否展开
    pub full: bool,
    /// 签筒是否展开（展开=纯抽签模式，独占整卡）
    pub open: bool,
    /// 宽屏独占模式：签文列限宽居中、字号放大
    wide: bool,
    /// 摇签筒的当前能量 0..1（起得快、落得慢）
    shake: f32,
    /// 是否正在摇：摇起来置真，静下来才出签
    shaking: bool,
    /// 静下来的持续时长（秒）
    calm: f32,
    /// 出签后的冷却（秒），避免手还没放下就又抽一签
    cool: f32,
}

impl Default for QianState {
    fn default() -> Self {
        Self {
            cat: 0,
            cur: None,
            revealed_at: 0.0,
            seed: new_seed(),
            full: false,
            open: false,
            wide: false,
            shake: 0.0,
            shaking: false,
            calm: 0.0,
            cool: 0.0,
        }
    }
}

impl QianState {
    pub fn draw(&mut self, ctx: &egui::Context) {
        let d = data();
        if d.is_empty() {
            return;
        }
        let b = &d[self.cat.min(d.len() - 1)];
        if b.slips.is_empty() {
            return;
        }
        let i = (next_rand(&mut self.seed) % b.slips.len() as u64) as usize;
        self.cur = Some(b.slips[i].clone());
        self.revealed_at = ctx.input(|i| i.time);
        self.full = false;
    }

    pub fn cat_name(&self) -> &'static str {
        let d = data();
        if d.is_empty() {
            "—"
        } else {
            Box::leak(d[self.cat.min(d.len() - 1)].name.clone().into_boxed_str())
        }
    }

    /// 顶栏用的一行：栏目下拉 + 抽签，占位很窄，塞在「今天」左边
    pub fn top_bar(&mut self, ui: &mut egui::Ui) {
        let d = data();
        if d.is_empty() {
            ui.label(RichText::new("签谱未载入").color(th::bad()));
            return;
        }
        self.cat = self.cat.min(d.len() - 1);

        // 「签筒」两字就是开关：收起=日历模式，展开=纯抽签模式（独占整卡）
        let (label, tip) = if self.open {
            ("签筒 收起", "收起到日历")
        } else {
            ("签筒 展开", "展开纯抽签模式")
        };
        let t = RichText::new(label)
            .size(11.5)
            .color(if self.open { th::muted() } else { th::accent() });
        if ui
            .add(
                egui::Button::new(t)
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, th::card_stroke()))
                    .corner_radius(CornerRadius::same(8)),
            )
            .on_hover_text(tip)
            .clicked()
        {
            self.open = !self.open;
        }
        egui::ComboBox::from_id_salt("qian-cat-top")
            .selected_text(
                RichText::new(&d[self.cat].name).size(11.0).color(th::txt()),
            )
            .width(96.0)
            .show_ui(ui, |ui| {
                for (i, b) in d.iter().enumerate() {
                    if ui
                        .selectable_label(i == self.cat, format!("{}（{} 支）", b.name, b.slips.len()))
                        .clicked()
                    {
                        self.cat = i;
                    }
                }
            });
        let btn = egui::Button::new(
            RichText::new(if self.cur.is_some() { "再抽一签" } else { "抽签" })
                .size(11.5)
                .color(th::cream()),
        )
        .fill(th::accent())
        .corner_radius(CornerRadius::same(8));
        if ui.add_sized([56.0, 24.0], btn).clicked() {
            self.open = true; // 抽签即进纯抽签模式
            self.draw(ui.ctx());
        }
    }

    /// 卡内签文区：常用栏快捷条 + 可滚动的签文
    pub fn body(&mut self, ui: &mut egui::Ui, body_h: f32, fill: bool) {
        let d = data();
        if d.is_empty() {
            return;
        }
        self.cat = self.cat.min(d.len() - 1);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

        let quick = [
            "圣母灵签",
            "观音灵签",
            "关帝灵签",
            "天后灵签",
            "财神灵签",
            "黄大仙灵签",
            "月老灵签",
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.label(
                RichText::new(format!("{} 栏 · {} 支", d.len(), stats().1))
                    .size(10.0)
                    .color(th::dim()),
            );
            ui.add_space(4.0);
            for q in quick {
                if let Some(i) = d.iter().position(|b| b.name == q) {
                    let on = i == self.cat;
                    let mut t = RichText::new(q.replace("灵签", "")).size(10.5);
                    t = if on { t.color(th::accent()).strong() } else { t.color(th::muted()) };
                    if ui.selectable_label(on, t).clicked() && !on {
                        self.cat = i;
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(6.0);

        // 摇一摇：手机摇动 → 签筒抖 → 停下自动出签
        self.shake_tick(ui);
        let t = ui.input(|i| i.time);
        // 墨水屏上竹筒不跟着晃：只把「摇签中」的提示点亮，摇完一次刷出签文
        let sh = if crate::eink::on() {
            if self.shaking { 0.16 } else { 0.0 }
        } else {
            self.shake
        };
        tube(ui, sh, t);

        self.wide = fill;
        let cur = self.cur.clone();
        ScrollArea::vertical()
            .id_salt("qian-body")
            .max_height(body_h)
            .auto_shrink([false, !fill])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 10.0);
                match &cur {
                    None => {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("心中默念所问之事，点右上「抽签」摇一签")
                                    .size(12.0)
                                    .color(th::muted()),
                            );
                        });
                        ui.add_space(8.0);
                    }
                    Some(s) => {
                        if self.wide {
                            // 独占整卡时不要把正文拉成一行超宽，限宽 880 居中
                            let cw = 880.0_f32.min(ui.available_width());
                            let pad = ((ui.available_width() - cw) * 0.5).max(0.0);
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                ui.vertical(|ui| {
                                    ui.set_width(cw);
                                    ui.set_max_width(cw);
                                    self.slip_ui(ui, s);
                                });
                            });
                        } else {
                            self.slip_ui(ui, s);
                        }
                    }
                }
            });
    }

    /// 在签筒还没展开时就摇起来了：先把动画拨到摇动中
    pub fn poke_shake(&mut self) {
        self.shaking = true;
        self.shake = self.shake.max(0.55);
        self.calm = 0.0;
    }

    /// 把传感器/键盘的抖动攒成动画能量；摇起来再静下来（约 0.45 秒）就出签。
    /// 桌面上按住空格键等同于摇晃手机。
    fn shake_tick(&mut self, ui: &egui::Ui) {
        let ek = crate::eink::on();
        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.1);
        if ui.input(|i| i.key_down(egui::Key::Space)) {
            crate::motion::bump(0.95);
        }
        let lv = crate::motion::level();
        if std::env::var_os("FLH_DEBUG_SHAKE").is_some() {
            eprintln!("[shake] lv={lv:.3} shake={:.3} shaking={} calm={:.3} dt={:.3}", self.shake, self.shaking, self.calm, dt);
        }
        // 起得快、落得慢
        self.shake = lv.max(self.shake - dt * 1.8);
        self.cool = (self.cool - dt).max(0.0);
        let real_shake = crate::motion::is_shaking() && self.cool <= 0.0;
        // 摇的时候要持续出帧，否则动画会停成一帧（墨水屏不需要，动画本来就关掉了）
        if !ek && (self.shake > 0.01 || lv > 0.01 || self.shaking) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        // 单次轻碰（点屏幕也会有一记脉冲）不算摇，要连续几下才进摇动状态
        if real_shake {
            self.shaking = true;
            self.calm = 0.0;
        } else if self.shaking {
            self.calm += dt;
            // 墨水屏帧率看运气（一帧可能要等上百毫秒），静默判据按帧数放宽
            let need = if ek { 0.10 } else { 0.45 };
            if self.calm > need && self.shake < if ek { 1.0 } else { 0.04 } {
                self.shaking = false;
                self.calm = 0.0;
                self.cool = 1.2;
                self.draw(ui.ctx());
            }
        }
    }

    fn slip_ui(&mut self, ui: &mut egui::Ui, s: &Slip) {
        // 签头：第N签 · 吉凶
        ui.horizontal(|ui| {
            let mut t = RichText::new(format!("第 {} 签", s.no)).size(12.0).color(th::dim());
            if s.no == 0 {
                t = RichText::new("签").size(12.0).color(th::dim());
            }
            ui.label(t);
            if !s.luck.is_empty() {
                ui.label(
                    RichText::new(format!("〔{}〕", s.luck))
                        .size(11.0)
                        .color(th::seal())
                        .strong(),
                );
            }
        });
        if !s.head.is_empty() {
            ui.label(RichText::new(&s.head).size(15.0).strong().color(th::txt()));
        }
        if !s.poem.is_empty() {
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(th::ink(12))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(if self.wide {
                    egui::Margin::symmetric(20, 18)
                } else {
                    egui::Margin::symmetric(12, 10)
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let big = self.wide;
                    let (fs, gap) = if big { (19.0, 6.0) } else { (14.0, 2.0) };
                    if big {
                        ui.add_space(6.0);
                    }
                    for line in split_verse(&s.poem) {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(line).size(fs).color(th::warm()));
                        });
                        ui.add_space(gap);
                    }
                    if big {
                        ui.add_space(6.0);
                    }
                });
        }

        if s.items.is_empty() {
            if s.poem.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("原页仅存签号，无签文")
                        .size(11.0)
                        .color(th::dim()),
                );
            }
            return;
        }
        ui.add_space(8.0);
        // 收起态宽屏可以多放几项，不浪费整卡的高度
        let keep = if self.wide { 6 } else { 3 };
        let n = if self.full { s.items.len() } else { s.items.len().min(keep) };
        for (k, v) in s.items.iter().take(n) {
            ui.label(
                RichText::new(k)
                    .size(11.0)
                    .color(th::accent())
                    .strong(),
            );
            // 收起态只留开头，免得一条长文把卡片撑爆
            let text = if self.full || v.chars().count() <= 66 {
                v.clone()
            } else {
                let mut t: String = v.chars().take(66).collect();
                t.push('…');
                t
            };
            ui.add(egui::Label::new(RichText::new(text).size(11.0).color(th::muted())).wrap());
            ui.add_space(4.0);
        }
        if s.items.len() > 3 {
            let t = if self.full {
                format!("收起（共 {} 项）", s.items.len())
            } else {
                format!("展开全部 {} 项", s.items.len())
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(t).size(10.5).color(th::dim()))
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, th::card_stroke()))
                        .corner_radius(CornerRadius::same(8)),
                )
                .clicked()
            {
                self.full = !self.full;
            }
        }
    }
}

/// 四句签诗按标点断行，长句自动两两成行
fn split_verse(poem: &str) -> Vec<String> {
    let p = poem.trim();
    if p.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<String> = p
        .split(['。', '；', ';', '\n'])
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() <= 1 {
        // 无句号：按逗号每两句一组
        let segs: Vec<&str> = p.split(['，', ',']).map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        if segs.len() > 2 {
            parts = segs.chunks(2).map(|c| c.join("，")).collect();
        } else {
            parts = vec![p.to_owned()];
        }
    }
    parts
        .into_iter()
        .map(|mut s| {
            if !s.ends_with('。') && !s.ends_with('？') && !s.ends_with('！') {
                s.push('。');
            }
            s
        })
        .collect()
}
/* ---------- 摇签筒 ---------- */

/// 按比例压暗（k>0）或提亮（k<0）
fn shade(c: egui::Color32, k: f32) -> egui::Color32 {
    let f = |v: u8| -> u8 {
        let v = v as f32;
        let o = if k > 0.0 { v * (1.0 - k) } else { v + (255.0 - v) * -k };
        o.clamp(0.0, 255.0) as u8
    };
    egui::Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// 签筒：一根竹筒插着一把签。静止时微微呼吸，摇起来整根跟着快摆、签条互相磕碰。
fn tube(ui: &mut egui::Ui, shake: f32, t: f64) {
    // 宽屏把签筒整体放大，别在整张卡里缩成一个小图标
    let s = if ui.available_width() > 520.0 { 1.5 } else { 1.0 };
    let h = 170.0 * s;
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::click_and_drag());
    if !ui.is_rect_visible(rect) {
        return;
    }
    // 桌面上没有加速度计：按住签筒来回拖，等同于摇手机
    if resp.dragged() {
        let d = resp.drag_delta().length();
        if d > 0.5 {
            crate::motion::bump((0.3 + d * 0.05).min(0.95));
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::Grab);
    let cx = rect.center().x;
    let tube_w = (50.0_f32 * s).min(rect.width() * 0.22);
    let half = tube_w * 0.5;
    let tube_h = 82.0 * s;
    let bottom = rect.bottom() - 26.0 * s;
    let rim_y = bottom - tube_h;
    let pivot = egui::pos2(cx, bottom);

    // 摆角：静止时一点点呼吸，摇起来是 10 Hz 左右的快摆
    let ang = (t * 1.5).sin() as f32 * 0.012 + (t * 10.5).sin() as f32 * 0.16 * shake;
    let sway = (t * 16.0).sin() as f32 * 3.0 * shake;
    let rot = |p: egui::Pos2| -> egui::Pos2 {
        let (s, c) = (ang.sin(), ang.cos());
        let v = p - pivot + vec2(sway, 0.0);
        pivot + vec2(v.x * c - v.y * s, v.x * s + v.y * c)
    };

    let p = ui.painter();
    let wood = th::warm();
    let deep = shade(wood, 0.62);
    let lite = shade(wood, -0.30);

    // 落影：筒底一圈虚影，免得像贴纸
    p.add(egui::Shape::ellipse_filled(
        egui::pos2(cx, bottom + 3.0 * s),
        vec2(half * 1.25, 5.0 * s),
        egui::Color32::from_black_alpha(70),
    ));

    // 签条：先画，筒身盖住下半截，看起来就是插在筒里
    let n = 9;
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let kick = (t * 8.0 + i as f64 * 1.9).sin() as f32;
        let len = (32.0 + ((i * 5) % 4) as f32 * 6.5) * s;
        let x = cx - half * 0.72 + f * half * 1.44;
        let base = rot(egui::pos2(x, rim_y + 12.0 * s));
        let tip = rot(egui::pos2(
            x + (f - 0.5) * 20.0 * s + kick * 3.2 * shake * s,
            rim_y - len + kick.abs() * 1.8 * s,
        ));
        p.line_segment([base, tip], Stroke::new(2.9 * s, th::cream_alpha(212)));
        // 签头：顶端一小段朱红
        let head = rot(egui::pos2(
            x + (f - 0.5) * 17.0 * s + kick * 2.8 * shake * s,
            rim_y - len + kick.abs() * 1.5 * s + 3.4 * s,
        ));
        p.line_segment([head, tip], Stroke::new(2.9 * s, th::seal()));
    }

    // 筒身：上宽下略收，收口才有竹筒的手感
    let hb = half * 0.93;
    let foot = bottom - 4.0 * s;
    let body = vec![
        rot(egui::pos2(cx - hb, foot)),
        rot(egui::pos2(cx + hb, foot)),
        rot(egui::pos2(cx + half, rim_y + 4.0)),
        rot(egui::pos2(cx - half, rim_y + 4.0)),
    ];
    p.add(egui::Shape::convex_polygon(body, wood, Stroke::new(1.0, deep)));
    // 左侧一道高光，右边压一道暗边，平面也能看出圆柱
    p.add(egui::Shape::convex_polygon(
        vec![
            rot(egui::pos2(cx - half + 3.0, rim_y + 6.0)),
            rot(egui::pos2(cx - half + 13.0, rim_y + 6.0)),
            rot(egui::pos2(cx - hb + 11.0, foot - 2.0)),
            rot(egui::pos2(cx - hb + 2.0, foot - 2.0)),
        ],
        egui::Color32::from_white_alpha(26),
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![
            rot(egui::pos2(cx + half - 5.0, rim_y + 6.0)),
            rot(egui::pos2(cx + half, rim_y + 6.0)),
            rot(egui::pos2(cx + hb, foot - 2.0)),
            rot(egui::pos2(cx + hb - 5.0, foot - 2.0)),
        ],
        egui::Color32::from_black_alpha(40),
        Stroke::NONE,
    ));
    // 竹节：两道横箍，各带一条高光
    for k in 1..3 {
        let y = bottom - tube_h * k as f32 / 3.0;
        let a = rot(egui::pos2(cx - half + 1.0, y));
        let b = rot(egui::pos2(cx + half - 1.0, y));
        p.line_segment([a, b], Stroke::new(1.8, deep));
        p.line_segment([a + vec2(0.0, 1.6), b + vec2(0.0, 1.6)], Stroke::new(1.0, lite));
    }
    // 筒底：椭圆收圆
    p.add(egui::Shape::ellipse_filled(
        rot(egui::pos2(cx, foot)),
        vec2(hb, 4.4 * s),
        shade(wood, 0.18),
    ));
    p.add(egui::Shape::ellipse_stroke(
        rot(egui::pos2(cx, foot)),
        vec2(hb, 4.4 * s),
        Stroke::new(1.0, deep),
    ));
    // 红绳与流苏
    let cord_y = rim_y + 18.0 * s;
    p.line_segment(
        [rot(egui::pos2(cx - half, cord_y)), rot(egui::pos2(cx + half, cord_y))],
        Stroke::new(3.0 * s, th::seal()),
    );
    p.circle_filled(rot(egui::pos2(cx, cord_y + 3.4 * s)), 1.9 * s, shade(th::seal(), 0.35));

    // 筒口：外圈亮木、内圈暗口，签条从暗口里伸出来
    let rim = rot(egui::pos2(cx, rim_y + 2.0));
    p.add(egui::Shape::ellipse_filled(rim, vec2(half + 0.8, 7.2 * s), lite));
    p.add(egui::Shape::ellipse_filled(rim, vec2(half - 3.0, 5.2 * s), shade(wood, 0.72)));
    p.add(egui::Shape::ellipse_stroke(
        rim,
        vec2(half + 0.8, 7.2 * s),
        Stroke::new(1.0, deep),
    ));

    // 提示
    let hint = if shake > 0.14 {
        "摇一摇…"
    } else {
        "摇一摇手机 · 停下自动出签"
    };
    p.text(
        egui::pos2(cx, rect.bottom() - 10.0 * s),
        egui::Align2::CENTER_CENTER,
        hint,
        egui::FontId::proportional(10.0 * s),
        if shake > 0.14 { th::accent() } else { th::dim() },
    );
}

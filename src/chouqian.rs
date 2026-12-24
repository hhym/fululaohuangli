//! 抽签：八十五栏 · 9456 支灵签
//!
//! 签筒完全离线，签谱随程序打包（assets/chouqian.tsv，85 栏 9456 支）：
//! 原 mingzimi 61 栏为基础，另并入天天灵签 / 君子阁 / 星尘算命三站新签本 26 栏，
//! 并对 20 个原签文残缺的栏目改用三站完整签本重排、剔除 2 个全栏无签诗的重复栏目。
//! 抽签只用系统时间做种子，不联网、不上报。

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use egui::{Align, CornerRadius, Layout, RichText, ScrollArea, Stroke, vec2};

use crate::theme as th;

/// 打包进二进制的签谱（gzip）：#cats 行 + 每支签一行
const RAW_GZ: &[u8] = include_bytes!("../assets/chouqian.tsv.gz");

/// 解压后的签谱文本，首次使用时解压一次（约 50ms）
fn raw() -> &'static str {
    static R: OnceLock<String> = OnceLock::new();
    R.get_or_init(|| {
        use std::io::Read;
        let mut s = String::new();
        if let Err(e) = flate2::read::GzDecoder::new(RAW_GZ).read_to_string(&mut s) {
            eprintln!("签谱解压失败: {e}");
        }
        s
    })
}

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
    for (i, line) in raw().lines().enumerate() {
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
            ("签筒 ▾", "收起到日历")
        } else {
            ("签筒 ▸", "展开纯抽签模式")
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
            "罗汉灵签",
            "诸葛神算",
            "文王神卦",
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
//! 抽签：六十一栏 · 6183 支灵签 + 铜钱课（六枚金钱课 64 卦 / 五枚观音灵课 32 课）
//!
//! 签筒完全离线，签谱随程序打包（assets/chouqian.tsv，61 栏 6183 支）；
//! 铜钱课的两副钱在 assets/jinqian.tsv（64 卦，带六爻）与 assets/lingke.tsv（32 课，带五钱课象）。
//! 抽签只用系统时间做种子，不联网、不上报。

use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use egui::{CornerRadius, RichText, ScrollArea, Stroke, vec2};

use crate::coin::{self, CoinDeck, Deck};
use crate::theme as th;

/// 打包进二进制的签谱：#cats 行 + 每支签一行
const RAW: &str = include_str!("../assets/chouqian.tsv");

/// 观音灵课（三十二感应课，五钱掷卦）：五枚铜钱的课象表，不进签筒栏目。
const LINGKE: &str = include_str!("../assets/lingke.tsv");

/// 金钱课（六十四卦金钱课）：六枚铜钱的卦表，第 7 列是六爻（自下而上，1=阳）。
const JINQIAN: &str = include_str!("../assets/jinqian.tsv");

#[derive(Clone, Default)]
pub struct Slip {
    pub no: u32,
    pub luck: String,
    pub head: String,
    pub poem: String,
    pub items: Vec<(String, String)>,
    /// 六爻自下而上（true=阳）。只有「金钱课」有，用来按六枚铜钱的正背对卦
    pub lines: Option<[bool; 6]>,
}

pub struct Bucket {
    pub name: String,
    pub slips: Vec<Slip>,
}

fn data() -> &'static Vec<Bucket> {
    static D: OnceLock<Vec<Bucket>> = OnceLock::new();
    D.get_or_init(parse_main)
}

/// 观音灵课：五枚铜钱掷出来的 32 课，不占签筒栏目
fn lingke() -> &'static Vec<Slip> {
    static D: OnceLock<Vec<Slip>> = OnceLock::new();
    D.get_or_init(|| parse_extra(LINGKE))
}

/// 金钱课：六枚铜钱摇出来的 64 卦，不占签筒栏目
fn jinqian() -> &'static Vec<Slip> {
    static D: OnceLock<Vec<Slip>> = OnceLock::new();
    D.get_or_init(|| parse_extra(JINQIAN))
}

/// 按铜钱落面对课：六枚走金钱课（六爻），五枚走观音灵课（五钱课象）
pub fn coin_draw(deck: Deck, faces: &[bool]) -> Option<Slip> {
    const EL: [char; 5] = ['金', '木', '水', '火', '土'];
    match deck {
        Deck::Six => {
            let mut key = [false; 6];
            for (i, k) in key.iter_mut().enumerate() {
                *k = *faces.get(i).unwrap_or(&false);
            }
            jinqian().iter().find(|s| s.lines == Some(key)).cloned()
        }
        Deck::Five => {
            let want: String = (0..5)
                .map(|i| {
                    if *faces.get(i).unwrap_or(&false) {
                        EL[i]
                    } else {
                        '○'
                    }
                })
                .collect();
            lingke()
                .iter()
                .find(|s| {
                    s.items
                        .iter()
                        .find(|(k, _)| k == "卦象")
                        .map(|(_, v)| {
                            v.chars()
                                .filter(|c| *c == '○' || EL.contains(c))
                                .take(5)
                                .collect::<String>()
                                == want
                        })
                        .unwrap_or(false)
                })
                .cloned()
        }
    }
}

fn parse_main() -> Vec<Bucket> {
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
            lines: None,
        });
    }
    out
}

/// 观音灵课：32 课，行格式与原签谱一致（cat 列恒 0，插入时忽略）
fn parse_lingke() -> Vec<Slip> {
    parse_extra(LINGKE)
}

/// 与主签谱同格式的补充签表（观音灵课、金钱课都用这个）
fn parse_extra(src: &str) -> Vec<Slip> {
    let mut out = Vec::new();
    for line in src.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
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
        let lines = f.get(6).and_then(|c| {
            let c = c.trim();
            if c.len() != 6 || !c.chars().all(|ch| ch == '0' || ch == '1') {
                return None;
            }
            let mut a = [false; 6];
            for (i, ch) in c.chars().enumerate() {
                a[i] = ch == '1';
            }
            Some(a)
        });
        out.push(Slip {
            no: f[1].parse().unwrap_or(0),
            luck: f[2].trim().to_owned(),
            head: f[3].trim().to_owned(),
            poem: f[4].trim().to_owned(),
            items,
            lines,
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

/// 铜钱课自检：64 / 32 种落面是不是都能对上唯一一课
pub fn coin_check() -> String {
    let mut out = String::new();
    let mut bad6 = 0;
    let mut set6 = std::collections::HashSet::new();
    for m in 0u32..64 {
        let faces: Vec<bool> = (0..6).map(|i| (m >> i) & 1 == 1).collect();
        match coin_draw(Deck::Six, &faces) {
            Some(s) => {
                set6.insert(s.head.clone());
            }
            None => bad6 += 1,
        }
    }
    let mut bad5 = 0;
    let mut set5 = std::collections::HashSet::new();
    for m in 0u32..32 {
        let faces: Vec<bool> = (0..5).map(|i| (m >> i) & 1 == 1).collect();
        match coin_draw(Deck::Five, &faces) {
            Some(s) => {
                set5.insert(s.head.clone());
            }
            None => bad5 += 1,
        }
    }
    out.push_str(&format!(
        "铜钱课：六枚 {:?} 对应 {}/64（缺 {}）\n",
        Deck::Six,
        set6.len(),
        bad6
    ));
    out.push_str(&format!(
        "铜钱课：五枚 {:?} 对应 {}/32（缺 {}）\n",
        Deck::Five,
        set5.len(),
        bad5
    ));
    if let Some(s) = coin_draw(Deck::Six, &[true; 6]) {
        out.push_str(&format!("六枚全阳 → {}\n", s.head));
    }
    if let Some(s) = coin_draw(Deck::Five, &[true; 5]) {
        out.push_str(&format!("五枚全字 → {}\n", s.head));
    }
    out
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

/// 摇签筒的时长：桌面走连续摆动（三下），墨水屏一帧一下、慢一点
fn shake_secs() -> f64 {
    if crate::eink::on() {
        // 三张定格 × 半秒：每一摆都留得住，出签排在第三摆之后
        1.5
    } else {
        1.05
    }
}

/// 抽法：竹筒摇签 / 铜钱掷卦
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Tube,
    Coin,
}

pub struct QianState {
    pub cat: usize,
    /// 抽法（竹筒 / 铜钱课），只在签筒展开时可选
    pub mode: Mode,
    /// 铜钱课那一副钱
    pub coin: CoinDeck,
    pub cur: Option<Slip>,
    pub revealed_at: f64,
    seed: u64,
    /// 正在摇：起摇时刻（egui 的 time）
    shake: Option<f64>,
    /// 本轮签筒已经摇出过签，得收起再展开才能再摇
    spent: bool,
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
            mode: Mode::Tube,
            coin: CoinDeck::default(),
            cur: None,
            revealed_at: 0.0,
            seed: new_seed(),
            shake: None,
            spent: false,
            full: false,
            open: false,
            wide: false,
        }
    }
}

impl QianState {
    /// 立即出签（命令行 `--qian=`、切换栏目后重抽都走这条，不进动画）
    pub fn draw(&mut self, ctx: &egui::Context) {
        self.pick(ctx);
    }

    fn pick(&mut self, ctx: &egui::Context) {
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

    /// 起摇：只在「签筒里还没摇出这一签」时成立
    fn begin_shake(&mut self, ctx: &egui::Context) {
        if self.spent || self.shake.is_some() {
            return;
        }
        self.shake = Some(ctx.input(|i| i.time));
        self.cur = None; // 摇的时候先把上一签收走
        self.full = false;
        ctx.request_repaint();
    }

    /// 摇满三下就出签；返回是否正在摇（调用方据此加快重绘）
    fn settle(&mut self, ctx: &egui::Context) -> bool {
        let Some(t0) = self.shake else {
            return false;
        };
        let now = ctx.input(|i| i.time);
        if now - t0 >= shake_secs() {
            self.shake = None;
            self.spent = true;
            self.pick(ctx);
            ctx.request_repaint();
            false
        } else {
            // 墨水屏一帧一下（三重摇姿各刷一次），普通屏按 16ms 走满帧
            let step = if crate::eink::on() { 500 } else { 16 };
            ctx.request_repaint_after(Duration::from_millis(step));
            true
        }
    }

    fn shaking(&self) -> bool {
        self.shake.is_some()
    }

    /// 掷六枚 / 五枚钱：每枚随机落面，翻完才出课
    fn begin_toss(&mut self, ctx: &egui::Context) {
        let n = self.coin.deck.n();
        self.coin.faces = (0..n)
            .map(|_| (next_rand(&mut self.seed) >> 20) & 1 == 1)
            .collect();
        self.coin.start = Some(ctx.input(|i| i.time));
        self.cur = None; // 上一课先收走
        self.full = false;
        ctx.request_repaint();
    }

    /// 钱停下来就出课；返回是否还在翻（调用方据此加快重绘）
    fn coin_settle(&mut self, ctx: &egui::Context) -> bool {
        let Some(t0) = self.coin.start else {
            return false;
        };
        let now = ctx.input(|i| i.time);
        if now - t0 >= coin::toss_secs() {
            self.coin.start = None;
            self.cur = coin_draw(self.coin.deck, &self.coin.faces);
            self.revealed_at = now;
            self.full = false;
            ctx.request_repaint();
            false
        } else {
            let step = if crate::eink::on() { 500 } else { 16 };
            ctx.request_repaint_after(Duration::from_millis(step));
            true
        }
    }

    /// 摇姿：返回 (摆幅包络, 相位)。相位 3 周 = 摇三下；墨水屏只给三张定格。
    fn shake_pose(&self, t: f64) -> (f32, f64) {
        let Some(t0) = self.shake else {
            return (0.0, 0.0);
        };
        let p = ((t - t0) / shake_secs()).clamp(0.0, 1.0);
        if crate::eink::on() {
            // 三帧：左、右、左，每帧一个静态姿势，不给墨水屏留残影
            let dir = if (p * 3.0).floor() as i32 % 2 == 0 { 1.0 } else { -1.0 };
            (0.9 * dir, 0.25)
        } else {
            let env = (1.0 - p).powf(0.35) as f32;
            (env, p * 3.0)
        }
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
            // 「下次打开签筒」才解锁：收起时清空本轮，再展开就能接着摇
            if self.open {
                self.spent = false;
                self.shake = None;
            }
        }
        // 抽法切换：「铜钱课」和「摇签」并排，铜钱课里再选六枚还是五枚
        if self.open {
            let coin_on = self.mode == Mode::Coin;
            let (label, tip) = if coin_on {
                ("竹筒", "换回摇签筒")
            } else {
                ("铜钱课", "改掷铜钱：六枚摇金钱课，五枚掷观音灵课")
            };
            let t = RichText::new(label)
                .size(11.0)
                .color(if coin_on { th::cream() } else { th::muted() });
            let b = egui::Button::new(t)
                .fill(if coin_on {
                    th::accent()
                } else {
                    egui::Color32::TRANSPARENT
                })
                .stroke(Stroke::new(
                    1.0,
                    if coin_on { th::accent() } else { th::card_stroke() },
                ))
                .corner_radius(CornerRadius::same(8));
            if ui.add_sized([50.0, 24.0], b).on_hover_text(tip).clicked() {
                self.mode = if coin_on { Mode::Tube } else { Mode::Coin };
                // 换抽法等于换一件事，手上的签/课先收走
                self.cur = None;
                self.spent = false;
                self.shake = None;
                self.coin.start = None;
            }
        }

        if self.open && self.mode == Mode::Coin {
            // 牌组＝枚数：六枚金钱课 / 五枚观音灵课
            egui::ComboBox::from_id_salt("qian-deck")
                .selected_text(
                    RichText::new(self.coin.deck.label())
                        .size(10.5)
                        .color(th::txt()),
                )
                .width(106.0)
                .show_ui(ui, |ui| {
                    for d in Deck::ALL {
                        if ui
                            .selectable_label(
                                d == self.coin.deck,
                                format!("{} · {}（{} 枚）", d.count_word(), d.name(), d.n()),
                            )
                            .clicked()
                            && d != self.coin.deck
                        {
                            self.coin.deck = d;
                            self.coin.resize();
                            self.cur = None;
                        }
                    }
                });

            let tossing = self.coin.tossing(ui.input(|i| i.time));
            let label = if tossing {
                "翻滚中"
            } else if self.cur.is_some() {
                "再掷一课"
            } else {
                "掷钱"
            };
            let live = !tossing;
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(11.5)
                    .color(if live { th::cream() } else { th::dim() }),
            )
            .fill(if live { th::accent() } else { th::ink(18) })
            .corner_radius(CornerRadius::same(8))
            .sense(if live { egui::Sense::click() } else { egui::Sense::hover() });
            if ui
                .add_sized([62.0, 24.0], btn)
                .on_hover_text(format!("掷 {} 枚铜钱", self.coin.deck.n()))
                .clicked()
            {
                self.open = true;
                self.begin_toss(ui.ctx());
            }
            return;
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
                        // 换了一栏就是另一只签筒，重新可摇
                        self.spent = false;
                        self.shake = None;
                    }
                }
            });
        // 签筒里一次只出一签：摇过之后按钮变灰，收起再展开才解锁
        let (label, live) = if self.shaking() {
            ("摇动中", false)
        } else if self.spent {
            ("已出签", false)
        } else if self.cur.is_some() {
            ("再摇一签", true)
        } else {
            ("摇签", true)
        };
        let btn = egui::Button::new(
            RichText::new(label)
                .size(11.5)
                .color(if live { th::cream() } else { th::dim() }),
        )
        .fill(if live { th::accent() } else { th::ink(18) })
        .corner_radius(CornerRadius::same(8))
        .sense(if live { egui::Sense::click() } else { egui::Sense::hover() });
        if ui
            .add_sized([56.0, 24.0], btn)
            .on_hover_text(if self.spent {
                "收起签筒再展开，才能再摇一签"
            } else {
                "摇三下，签自落"
            })
            .clicked()
        {
            // 日历模式下点「摇签」＝顺手把签筒展开，这一下也算「打开签筒」
            if !self.open {
                self.open = true;
                self.spent = false;
            }
            self.mode = Mode::Tube;
            self.begin_shake(ui.ctx());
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

        // 栏目快捷条只在竹筒里用；铜钱课用的是另一套卦表，别让它误导
        if self.mode == Mode::Tube {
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
                        t = if on {
                            t.color(th::accent()).strong()
                        } else {
                            t.color(th::muted())
                        };
                        if ui.selectable_label(on, t).clicked() && !on {
                            self.cat = i;
                        }
                    }
                }
            });
        }
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(6.0);

        // 摇满三下就出签 / 钱停就出课（这一步要在画之前，出结果当帧就能看到签文）
        self.settle(ui.ctx());
        self.coin_settle(ui.ctx());
        let t = ui.input(|i| i.time);
        let top0 = ui.cursor().top();
        if self.mode == Mode::Coin {
            // 出了课就把钱缩成一排，把高度让给签文
            let compact = self.cur.is_some() && !self.coin.tossing(t);
            let n = self.coin.deck.n();
            let tossing = self.coin.tossing(t);
            let blank = self.cur.is_none() && !tossing;
            coin::view(ui, t, &self.coin, compact, blank);
            ui.add_space(2.0);
            ui.vertical_centered(|ui| {
                let (txt, col) = if tossing {
                    (format!("{n} 枚铜钱翻滚中……"), th::accent())
                } else if self.cur.is_some() {
                    (
                        format!("{} 钱已定 · 可再掷一课，或往下拉看解", self.coin.deck.count_word()),
                        th::dim(),
                    )
                } else {
                    (
                        format!("心中默念所问之事，点「掷钱」掷 {n} 枚"),
                        th::muted(),
                    )
                };
                ui.label(RichText::new(txt).size(10.5).color(col));
            });
        } else {
            let (swing, phase) = self.shake_pose(t);
            // 出签之后签筒收一半，把高度让给签文（解签要能往下拉得动）
            let compact = self.cur.is_some() && !self.shaking();
            tube(ui, t, swing, phase, compact);
            if self.shaking() {
                ui.add_space(2.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("摇一摇……")
                            .size(11.0)
                            .color(th::accent())
                            .strong(),
                    );
                });
            } else if self.spent {
                ui.add_space(2.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("签已落 · 收起签筒再展开，可再摇一签")
                            .size(10.5)
                            .color(th::dim()),
                    );
                });
            }
        }

        self.wide = fill;
        let cur = self.cur.clone();
        // 签筒和提示占掉多少，签文区就只拿剩下的，免得滚动条被卡片裁到屏幕外
        let used = ui.cursor().top() - top0;
        let list_h = (body_h - used).max(140.0);
        ScrollArea::vertical()
            .id_salt("qian-body")
            .max_height(list_h)
            .auto_shrink([false, !fill])
            // 触屏要能直接往下拖：默认只在识别到触摸屏时才开，这里强制打开
            .scroll_source(egui::scroll_area::ScrollSource::ALL)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                // 签文里的 Label 一旦可选，手指往下拖就变成「选字」而不是滚动
                ui.style_mut().interaction.selectable_labels = false;
                ui.set_width(ui.available_width() - 10.0);
                match &cur {
                    None => {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            if self.mode == Mode::Tube {
                                ui.label(
                                    RichText::new("心中默念所问之事，点右上「摇签」摇三下")
                                        .size(12.0)
                                        .color(th::muted()),
                                );
                            }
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

/// 签筒：一根竹筒插着一把签，静止时微微呼吸（只是装饰，不再响应摇动）
fn tube(ui: &mut egui::Ui, t: f64, swing: f32, phase: f64, compact: bool) {
    // 宽屏把签筒整体放大，别在整张卡里缩成一个小图标；
    // 出了签就收成小筒，剩下的高度留给签文
    let mut s = if ui.available_width() > 520.0 { 1.5 } else { 1.0 };
    let mut h = 170.0 * s;
    if compact {
        // 出签后缩成一枚小筒，只当氛围，高度让给签文
        s = 0.38;
        h = 64.0;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let cx = rect.center().x;
    let tube_w = (50.0_f32 * s).min(rect.width() * 0.22);
    let half = tube_w * 0.5;
    let tube_h = 82.0 * s;
    // 摇动时整根筒会离地颠一下，静止时只有极轻的呼吸
    let wob = (phase * std::f64::consts::TAU).sin() as f32;
    let lift = swing * wob.abs() * 3.2;
    let bottom = rect.bottom() - 26.0 * s - lift;
    let rim_y = bottom - tube_h;
    let pivot = egui::pos2(cx, bottom);

    let ang = (t * 1.5).sin() as f32 * 0.012 + swing * wob * 0.22;
    let rot = |p: egui::Pos2| -> egui::Pos2 {
        let (s, c) = (ang.sin(), ang.cos());
        let v = p - pivot;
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
        // 摇起来签条互相磕碰，幅度随摆幅放大
        let kick = (t * 8.0 + i as f64 * 1.9).sin() as f32 * (1.0 + swing.abs() * 2.6);
        let len = (32.0 + ((i * 5) % 4) as f32 * 6.5) * s;
        let x = cx - half * 0.72 + f * half * 1.44;
        let base = rot(egui::pos2(x, rim_y + 12.0 * s));
        let tip = rot(egui::pos2(
            x + (f - 0.5) * 20.0 * s,
            rim_y - len + kick.abs() * 1.8 * s,
        ));
        p.line_segment([base, tip], Stroke::new(2.9 * s, th::cream_alpha(212)));
        // 签头：顶端一小段朱红
        let head = rot(egui::pos2(
            x + (f - 0.5) * 17.0 * s,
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

    // 引子在签筒下方单独一行，这里不再重复写一遍
}

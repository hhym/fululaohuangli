//! 福禄老黄历 —— 照 0.5.6 版式排的新外壳（Rust + egui / fulu-ui）。
//!
//! 一屏两块卡：
//! - 时钟卡：数码管 / 翻页 / 发光 三种时间显示 + 一排配色色点
//! - 日历卡：年历 / 月历 / 日历 三个视图 + 签筒视图（抽签）
//!
//! 日历卡里按 0.5.6 的顺序排：日期胶囊 → 巨型红字日（两侧竖排干支）→ 彭祖百忌 →
//! 宜/忌 → 纳音值神建除星宿 → 暗红农历横幅 → 七日条 → 本月节气。
//! 底部状态条左边是「时间 时辰 值神」，右边是配色名切换。

mod almanac;
mod coin_data;
mod eink;
mod panchang;
mod signs;
mod view_cal;
mod view_clock;
mod view_coin;
mod view_sign;

use std::sync::OnceLock;

use almanac::AlmanacDay;
use chrono::{Datelike, Local, NaiveDate, Timelike};
use fulu_ui::prelude::*;
use view_cal::DayClick;
use view_clock::ClockStyle;

const APP_NAME: &str = "fulu-huangli";
const TITLE: &str = "福禄老黄历";
const SUBTITLE: &str = "万年历 · 六十甲子 · 宜忌冲煞 · 六十一栏灵签";

/// 摇签动画时长（秒）
const SHAKE_SECS: f64 = 0.9;

/// 日历卡里的视图（三个历 + 签筒 + 铜钱卦）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Year,
    Month,
    Cal,
    Sign,
    Coin,
}

impl View {
    const TABS: [View; 3] = [View::Year, View::Month, View::Cal];

    fn id(self) -> &'static str {
        match self {
            View::Year => "year",
            View::Month => "month",
            View::Cal => "cal",
            View::Sign => "sign",
            View::Coin => "coin",
        }
    }

    fn label(self) -> &'static str {
        match self {
            View::Year => "年历",
            View::Month => "月历",
            View::Cal => "日历",
            View::Sign => "签筒",
            View::Coin => "铜钱卦",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "year" | "年历" => Some(View::Year),
            "month" | "月历" => Some(View::Month),
            "cal" | "日历" => Some(View::Cal),
            "sign" | "签筒" => Some(View::Sign),
            "coin" | "铜钱卦" => Some(View::Coin),
            _ => None,
        }
    }
}

struct Huangli {
    theme: ThemeState,
    /// 相对今天的偏移天数，0 就是今天
    offset: i64,
    day: AlmanacDay,
    /// 当前视图
    view: View,
    /// 时间显示样式
    clock: ClockStyle,
    /// 窄屏下时钟卡收起（省出竖向空间）
    clock_fold: bool,
    /// 当前选的那一套，None = 全部签筒一起摇
    deck: Option<usize>,
    /// 当前这一签出自哪一套（全部签筒时用来标出处）
    sign_deck: usize,
    sign: signs::Sign,
    /// 签筒口筛选：只有这口筒的套签参与摇
    tube: Option<&'static str>,
    /// 摇签动画起始时刻（egui 的 time），None 表示静止
    shake_t0: Option<f64>,
    /// 「选签谱」窗口开着没
    picker: bool,
    /// 选签谱里的搜索词
    deck_q: String,
    /// 第几次打开选签谱：换个 ScrollArea id，保证每次都从筒头看起
    picker_seq: u32,
    /// 铜钱卦（金钱卦 / 观音灵课）
    coin: view_coin::CoinState,
    /// 上一帧的（配色下标, 钱样），用来判断哪边先动，做联动
    link: (usize, view_coin::CoinStyle),
}

impl Huangli {
    fn new(store: &mut Store) -> Self {
        let mut theme = ThemeState::load(store);
        // 首次启动照着 0.5.6 的「松墨绿」淡绿纸面来
        if store.get("theme.palette").is_none() {
            theme.index = 11;
            theme.mode = Mode::Light;
        }
        let offset = store
            .get("day.offset")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let day = almanac::for_date(almanac::shifted(offset));

        // 默认停在签筒第一套（妙峰山圣母灵签）
        let default_deck = signs::DECKS
            .iter()
            .position(|d| d.key == "miaofeng-shengmu")
            .unwrap_or(0);
        let deck = match store.get("sign.deck") {
            Some("all") => None,
            Some(key) => signs::DECKS.iter().position(|d| d.key == key),
            None => Some(default_deck),
        };
        // 签记成「套#号」，这样「全部签筒」摇出来的签也知道出处
        let (sign_deck, sign) = match store.get("sign.pick") {
            Some(pick) => parse_pick(&pick).unwrap_or_else(|| {
                let d = deck.unwrap_or(default_deck);
                (d, today_sign(d))
            }),
            None => {
                let d = deck.unwrap_or(default_deck);
                (d, today_sign(d))
            }
        };
        let view = store
            .get("view.kind")
            .and_then(View::parse)
            .unwrap_or(View::Cal);
        // 没存过钱样时，按当前配色推一套（鼠尾草绿银币 / 雾蓝岩灰古钱 / 深紫霓虹朱砂）
        let mut coin_style = store
            .get("coin.style")
            .and_then(view_coin::CoinStyle::parse);
        if coin_style.is_none() {
            coin_style = view_coin::style_for_palette(theme.palette().id);
        }
        let clock = if eink::on() {
            ClockStyle::Digital
        } else {
            store
                .get("clock.style")
                .and_then(ClockStyle::parse)
                .unwrap_or(ClockStyle::Glow)
        };
        let mut coin = view_coin::CoinState::default();
        if let Some(k) = store.get("coin.kind").and_then(view_coin::CoinKind::parse) {
            coin.kind = k;
        }
        if let Some(k) = store.get("coin.skin").and_then(view_coin::CoinSkin::parse) {
            coin.skin = k;
        }
        // 老配置可能指到本课没有的钱皮，退回本课第一副
        if !view_coin::skins_for(coin.kind).contains(&coin.skin) {
            coin.skin = view_coin::skins_for(coin.kind)[0];
        }
        if let Some(f) = coin_style {
            coin.style = f;
        }
        if let Some(cs) = store.get("coin.set").and_then(view_coin::CoinSet::parse) {
            coin.set = cs;
        }
        let tube = store
            .get("sign.tube")
            .filter(|s| !s.is_empty())
            .and_then(|s| tube_names().iter().find(|t| **t == s).copied());

        let mut clock_fold = store.get("clock.fold").map(|v| v == "1").unwrap_or(false);
        // 墨水屏：纸面浅色、数码管定格、时钟默认收起，尽量少刷新
        if eink::on() {
            // 墨水屏固定浅色纸面（雾蓝岩灰最接近白纸），深色配色一律不用
            theme.mode = Mode::Light;
            theme.index = 10;
            clock_fold = true;
        }
        let link = (theme.index, coin.style);
        Self {
            theme,
            offset,
            day,
            view,
            clock,
            clock_fold,
            deck,
            sign_deck,
            sign,
            tube,
            shake_t0: None,
            picker: false,
            deck_q: String::new(),
            picker_seq: 0,
            link,
            coin,
        }
    }

    /// 配色与钱样联动：谁先变就跟谁。配色变了带钱样，钱样变了带配色
    fn sync_link(&mut self) {
        let now = (self.theme.index, self.coin.style);
        if now == self.link {
            return;
        }
        let (prev_pal, prev_style) = self.link;
        if now.0 != prev_pal {
            if let Some(sty) = view_coin::style_for_palette(self.theme.palette().id) {
                self.coin.style = sty;
            }
        } else if now.1 != prev_style {
            if let Some(id) = view_coin::palette_for_style(now.1) {
                if let Some(i) = fulu_ui::palette::index_of(id) {
                    self.theme.index = i;
                }
            }
        }
        self.link = (self.theme.index, self.coin.style);
    }

    /// 摇签：记下起始时刻，动画跑完再落签
    fn start_shake(&mut self, now: f64) {
        if self.shake_t0.is_some() {
            return;
        }
        self.view = View::Sign;
        if eink::on() {
            // 墨水屏不做摆动动画：直接落签，只重画一次
            self.draw_sign();
            return;
        }
        self.shake_t0 = Some(now);
    }

    /// 抽一签：拿时钟纳秒当随机源，跟上一签重复就往前挪
    fn draw_sign(&mut self) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0) as usize;
        let (deck, sign) = match self.deck {
            Some(d) if self.tube.map(|t| signs::DECKS[d].tube == t).unwrap_or(true) => {
                let dk = &signs::DECKS[d];
                (d, dk.signs[(nanos / 7) % dk.signs.len()])
            }
            // 全部签筒（或当前签本不在这口筒里）：按各套签数占比落签
            _ => {
                let pool: Vec<usize> = signs::DECKS
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| self.tube.map(|t| d.tube == t).unwrap_or(true))
                    .map(|(i, _)| i)
                    .collect();
                let total: usize = pool.iter().map(|i| signs::DECKS[*i].signs.len()).sum();
                let mut k = (nanos / 7) % total.max(1);
                let mut hit = *pool.first().unwrap_or(&0);
                for i in &pool {
                    let len = signs::DECKS[*i].signs.len();
                    if k < len {
                        hit = *i;
                        break;
                    }
                    k -= len;
                }
                let dk = &signs::DECKS[hit];
                (hit, dk.signs[k.min(dk.signs.len() - 1)])
            }
        };
        // 抽到跟上一签一样就顺延一签，免得看着像没反应
        if deck == self.sign_deck && sign.no == self.sign.no {
            let dk = &signs::DECKS[deck];
            let i = dk.signs.iter().position(|s| s.no == sign.no).unwrap_or(0);
            self.sign_deck = deck;
            self.sign = dk.signs[(i + 1) % dk.signs.len()];
            return;
        }
        self.sign_deck = deck;
        self.sign = sign;
    }

    fn jump(&mut self, offset: i64) {
        self.offset = offset;
        self.day = almanac::for_date(almanac::shifted(offset));
    }

    /// 跳到某一天
    fn jump_to(&mut self, date: NaiveDate) {
        let today = almanac::today();
        self.jump((date - today).num_days());
    }

    /// 签本按钮：点开选签谱窗口
    fn deck_button(&mut self, ui: &mut egui::Ui, th: &Theme, disabled: bool) {
        // 箭头用 › ：egui 自带字体里没有 ▾，会画成豆腐块
        let text = match self.deck {
            Some(d) => format!("{} ›", signs::DECKS[d].name),
            None => format!("全部签筒 · {} 支 ›", signs::total()),
        };
        if widgets::chip(ui, th, &text, !disabled).clicked() && !disabled {
            self.picker = true;
            self.picker_seq = self.picker_seq.wrapping_add(1);
        }
    }

    /// 选签谱：一屏看全，带搜索
    ///
    /// `avail_w` 是主内容区的可用宽度（逻辑点）。窗口宽按它算而不是
    /// `screen_rect()`：窄屏用 540 定宽会让右边那截（套数/支数、关闭钮）被裁掉。
    fn deck_window(&mut self, ctx: &egui::Context, th: &Theme, avail_w: f32) {
        if !self.picker {
            return;
        }
        let mut open = true;
        let mut chosen: Option<Option<usize>> = None;
        let narrow_win = avail_w < 470.0;
        let (win_w, win_h) = if narrow_win {
            (
                (avail_w - 8.0).max(280.0),
                (avail_w * 1.55).clamp(360.0, 560.0),
            )
        } else {
            (540.0, 500.0)
        };
        egui::Window::new("选签谱")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(win_w, win_h))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("搜").size(th.fs_small).color(th.text_weak));
                    if narrow_win {
                        let w = (ui.available_width() - 8.0).max(120.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.deck_q)
                                .hint_text("套名，如 关帝 / 观音")
                                .desired_width(w),
                        );
                    } else {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.deck_q)
                                .hint_text("套名，如 关帝 / 黄大仙 / 观音")
                                .desired_width(280.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            widgets::hint(
                                ui,
                                th,
                                &format!("{} 套 {} 支", signs::DECKS.len(), signs::total()),
                            );
                        });
                    }
                });
                if narrow_win {
                    widgets::hint(
                        ui,
                        th,
                        &format!("{} 套 · {} 支", signs::DECKS.len(), signs::total()),
                    );
                }
                ui.add_space(6.0);
                widgets::divider(ui, th);
                ui.add_space(6.0);
                let q = self.deck_q.trim().to_lowercase();
                egui::ScrollArea::vertical()
                    .id_salt(("sign_deck_list", self.picker_seq))
                    .auto_shrink([false, false])
                    .max_height(if narrow_win { win_h - 96.0 } else { 400.0 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if q.is_empty() || "全部".contains(&q) || "all".contains(&q) {
                            if ui
                                .selectable_label(
                                    self.deck.is_none(),
                                    "全部签筒（合辑全筒，摇到哪套标哪套）",
                                )
                                .clicked()
                            {
                                chosen = Some(None);
                            }
                        }
                        for (i, d) in signs::DECKS.iter().enumerate() {
                            if !q.is_empty() && !d.name.to_lowercase().contains(&q) {
                                continue;
                            }
                            let label = format!("{}　{}　·　{} 签", d.tube, d.name, d.signs.len());
                            if ui.selectable_label(self.deck == Some(i), label).clicked() {
                                chosen = Some(Some(i));
                            }
                        }
                    });
            });
        if let Some(pick) = chosen {
            self.deck = pick;
            self.tube = None;
            self.shake_t0 = None;
            if let Some(i) = pick {
                self.sign_deck = i;
                self.sign = today_sign(i);
            }
            self.picker = false;
        }
        if !open {
            self.picker = false;
        }
    }

    /// 日历卡的头一行：年历/月历/日历 + 抽签、签本、签筒、今天、前后翻
    fn header_row(&mut self, ui: &mut egui::Ui, th: &Theme, now: f64) {
        let mut goto = None;
        if fulu_ui::narrow(ui) {
            // 窄屏：第一行三个历 + 今天/前后翻，第二行 抽签/签本/铜钱卦/签筒
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for v in View::TABS {
                    if widgets::chip(ui, th, v.label(), self.view == v).clicked() {
                        goto = Some(v);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if widgets::chip(ui, th, "›", false).clicked() {
                        let o = self.offset;
                        self.jump(o + 1);
                    }
                    if widgets::chip(ui, th, "‹", false).clicked() {
                        let o = self.offset;
                        self.jump(o - 1);
                    }
                    if widgets::chip(ui, th, "今天", self.offset != 0).clicked() {
                        self.jump(0);
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if self.view != View::Sign && self.view != View::Coin && solid(ui, th, "抽签").clicked()
                {
                    self.start_shake(now);
                }
                if self.view != View::Coin {
                    self.deck_button(ui, th, false);
                }
                if widgets::chip(ui, th, "铜钱卦", self.view == View::Coin).clicked() {
                    goto = Some(View::Coin);
                }
                if widgets::chip(ui, th, "签筒", self.view == View::Sign).clicked() {
                    goto = Some(View::Sign);
                }
            });
            if let Some(v) = goto {
                self.view = v;
            }
            return;
        }
        ui.horizontal(|ui| {
            for v in View::TABS {
                if widgets::chip(ui, th, v.label(), self.view == v).clicked() {
                    goto = Some(v);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::chip(ui, th, "›", false).clicked() {
                    let o = self.offset;
                    self.jump(o + 1);
                }
                if widgets::chip(ui, th, "‹", false).clicked() {
                    let o = self.offset;
                    self.jump(o - 1);
                }
                if widgets::chip(ui, th, "今天", self.offset != 0).clicked() {
                    self.jump(0);
                }
                if widgets::chip(ui, th, "签筒", self.view == View::Sign).clicked() {
                    goto = Some(View::Sign);
                }
                if widgets::chip(ui, th, "铜钱卦", self.view == View::Coin).clicked() {
                    goto = Some(View::Coin);
                }
                if self.view != View::Coin {
                    self.deck_button(ui, th, false);
                }
                if self.view != View::Sign && self.view != View::Coin && solid(ui, th, "抽签").clicked()
                {
                    self.start_shake(now);
                }
            });
        });
        if let Some(v) = goto {
            self.view = v;
        }
    }

    /// 签筒视图：筒口分组 + 签的正身
    fn sign_body(&mut self, ui: &mut egui::Ui, th: &Theme, now: f64) {
        // 先量好这一层的宽度：顶部按钮行会把父级撑宽，
        // 后面筒口胶囊、签诗块都按这个上限收边，免得整页溢出右边。
        let cap = ui.available_width();
        let mut shaking = false;
        if let Some(t0) = self.shake_t0 {
            if now - t0 >= SHAKE_SECS {
                self.shake_t0 = None;
                self.draw_sign();
            } else {
                shaking = true;
                ui.ctx().request_repaint();
            }
        }
        let phase = self.shake_t0.map(|t0| (now - t0) as f32);

        if fulu_ui::narrow(ui) {
            // 窄屏：筒 + 标题 + 按钮换行排，右上的「几套几支」小字省掉
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                draw_tube(ui, th, phase);
                ui.add_space(2.0);
                widgets::section(ui, th, "签筒");
                let label = if shaking { "摇动中…" } else { "再抽一签" };
                if solid(ui, th, label).clicked() && !shaking {
                    self.start_shake(now);
                }
                self.deck_button(ui, th, shaking);
            });
        } else {
            ui.horizontal(|ui| {
                draw_tube(ui, th, phase);
                ui.add_space(4.0);
                widgets::section(ui, th, "签筒");
                ui.add_space(8.0);
                let label = if shaking { "摇动中…" } else { "再抽一签" };
                if solid(ui, th, label).clicked() && !shaking {
                    self.start_shake(now);
                }
                self.deck_button(ui, th, shaking);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    widgets::hint(
                        ui,
                        th,
                        &format!("{} 套 · {} 支", signs::DECKS.len(), signs::total()),
                    );
                });
            });
        }
        ui.add_space(6.0);

        // 筒口：全部 + 签数最多的几口筒
        // 胶囊装在 Frame 里，`horizontal_wrapped` 不肯给它换行，只会把父级撑宽，
        // 所以这里自己按每行 4 个排，行宽不会越界。
        let mut pick_tube: Option<Option<&'static str>> = None;
        // 窄屏竖向金贵：只给 6 口筒（合「全部」共 7 枚，两行排完），
        // 要更多筒就去「签本」里选。
        let tubes = if fulu_ui::narrow(ui) { top_tubes(6) } else { top_tubes(8) };
        if fulu_ui::narrow(ui) {
            // 窄屏：把「全部」并进同一串，每行 4 枚
            let mut items: Vec<Option<&'static str>> = vec![None];
            items.extend(tubes.iter().map(|(t, _, _)| Some(*t)));
            for chunk in items.chunks(4) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for it in chunk {
                        match it {
                            None => {
                                if widgets::chip(ui, th, "全部", self.tube.is_none()).clicked() {
                                    pick_tube = Some(None);
                                }
                            }
                            Some(tube) => {
                                if widgets::chip(ui, th, tube, self.tube == Some(*tube)).clicked() {
                                    pick_tube = Some(Some(*tube));
                                }
                            }
                        }
                    }
                });
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                if widgets::chip(ui, th, "全部", self.tube.is_none()).clicked() {
                    pick_tube = Some(None);
                }
                for (tube, _decks, _cnt) in tubes {
                    if widgets::chip(ui, th, tube, self.tube == Some(*tube)).clicked() {
                        pick_tube = Some(Some(*tube));
                    }
                }
            });
        }
        if let Some(t) = pick_tube {
            self.tube = t;
        }
        ui.add_space(8.0);
        widgets::divider(ui, th);
        ui.add_space(8.0);

        // 摇的时候签号抖两下
        if let Some(ph) = phase {
            ui.add_space(((ph * 40.0).sin() * 2.0).max(0.0));
        }
        view_sign::sign_view(ui, th, &signs::DECKS[self.sign_deck], &self.sign, cap);
    }

    /// 月历卡头
    fn month_head(&self, ui: &mut egui::Ui, th: &Theme, date: NaiveDate) {
        // 用月中那一天：月初可能还在上一个节气月
        let mid = NaiveDate::from_ymd_opt(date.year(), date.month(), 15).unwrap_or(date);
        let d = almanac::for_date(mid);
        ui.vertical_centered(|ui| {
            // 窄屏一行放不下四段，拆成两行
            let text = if fulu_ui::narrow(ui) {
                format!(
                    "{}年{}月　{}月\n农历{}　第 {} 甲子",
                    date.year(),
                    date.month(),
                    d.month_ganzhi,
                    d.lunar_month_short,
                    d.jiazi_month
                )
            } else {
                format!(
                    "{}年{}月　{}月　农历{}　第 {} 甲子",
                    date.year(),
                    date.month(),
                    d.month_ganzhi,
                    d.lunar_month_short,
                    d.jiazi_month
                )
            };
            ui.label(RichText::new(text).size(th.fs_body).color(th.text));
        });
    }

    /// 年历卡头
    fn year_head(&self, ui: &mut egui::Ui, th: &Theme, year: i32) {
        let first = NaiveDate::from_ymd_opt(year, 7, 1);
        let narrow = fulu_ui::narrow(ui);
        let text = match first {
            Some(f) => {
                let d = almanac::for_date(f);
                if narrow {
                    // 窄屏拆两行：年号一行，干支/甲子一行，免得「甲子」孤零零掉下去
                    format!(
                        "{}　{}年\n{}年（{}）　第 {} 甲子",
                        d.huangdi, year, d.year_ganzhi, d.zodiac, d.jiazi_year
                    )
                } else {
                    format!(
                        "{}　{}年　{}年（{}）　第 {} 甲子",
                        d.huangdi, year, d.year_ganzhi, d.zodiac, d.jiazi_year
                    )
                }
            }
            None => format!("{}年", year),
        };
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(text).size(th.fs_body).color(th.text));
        });
    }
}

impl FuluApp for Huangli {
    fn title(&self) -> &str {
        TITLE
    }

    fn subline(&self, _th: &Theme) -> String {
        SUBTITLE.to_string()
    }

    fn theme_state(&mut self) -> &mut ThemeState {
        &mut self.theme
    }

    fn footer_left(&self) -> Option<String> {
        let now = Local::now();
        // 墨水屏一分钟刷一次，秒是假的
        let t = if eink::on() {
            now.format("%H:%M").to_string()
        } else {
            now.format("%H:%M:%S").to_string()
        };
        Some(format!(
            "{} {} · {}（{}）",
            t,
            self.day.hour_text,
            self.day.zhishen,
            if self.day.huangdao { "吉" } else { "凶" }
        ))
    }

    fn footer_themes(&self) -> Vec<(usize, String)> {
        if eink::on() {
            // 墨水屏只留四套浅色，深色在一屏黑白上直接糊成一片
            return [6usize, 10, 11, 12]
                .iter()
                .map(|&i| (i, fulu_ui::palette::get(i).name.to_string()))
                .collect();
        }
        // 底部常用六套：名字直接取配色板，避免「午夜紫」其实指着深紫霓虹这种错位
        [1usize, 0, 7, 8, 10, 11]
            .iter()
            .map(|&i| (i, fulu_ui::palette::get(i).name.to_string()))
            .collect()
    }

    fn light_locked(&self) -> bool {
        // 墨屏固定浅色纸面，深浅开关只是摆设
        eink::on()
    }

    fn save_settings(&self, store: &mut Store) {
        store.set("day.offset", self.offset.to_string());
        store.set(
            "sign.deck",
            match self.deck {
                Some(d) => signs::DECKS[d].key,
                None => "all",
            },
        );
        store.set(
            "sign.pick",
            format!("{}#{}", signs::DECKS[self.sign_deck].key, self.sign.no),
        );
        store.set("view.kind", self.view.id());
        store.set("clock.style", self.clock.id());
        store.set("clock.fold", if self.clock_fold { "1" } else { "0" });
        store.set("sign.tube", self.tube.unwrap_or(""));
        store.set("coin.kind", self.coin.kind.id());
        store.set("coin.skin", view_coin::SKINS[self.coin.skin.min(view_coin::SKINS.len() - 1)].id);
        store.set("coin.style", self.coin.style.id());
        store.set("coin.set", self.coin.set.id());
    }

    fn repaint_after(&self) -> Option<std::time::Duration> {
        if eink::on() {
            // 墨水屏只等下一个整分，别每一秒整屏刷一次
            return chrono::Local::now()
                .with_second(0)
                .and_then(|t| t.with_nanosecond(0))
                .map(|t| {
                    let now = chrono::Local::now();
                    let gap = (t + chrono::Duration::minutes(1)) - now;
                    std::time::Duration::from_millis(gap.num_milliseconds().max(1000) as u64)
                });
        }
        // 时钟要按秒走
        Some(std::time::Duration::from_millis(200))
    }

    fn body(&mut self, ui: &mut egui::Ui, th: &Theme) {
        self.sync_link();
        let now = ui.input(|i| i.time);
        // 这一层的可用宽（逻辑点）：弹窗宽度一律按它算，别信 screen_rect
        let body_w = ui.available_width();

        // ── 1. 时钟卡
        if let Some(i) = view_clock::clock_card(
            ui,
            th,
            &mut self.clock,
            self.theme.index,
            &format!("{} · {}", self.day.hour_text, self.day.zhishen),
            &mut self.clock_fold,
        ) {
            self.theme.index = i;
        }

        ui.add_space(10.0);

        // ── 2. 日历卡
        widgets::card(ui, th, |ui| {
            self.header_row(ui, th, now);
            ui.add_space(8.0);
            widgets::divider(ui, th);
            ui.add_space(10.0);

            match self.view {
                View::Cal => {
                    if let Some(dir) = view_cal::day_view(ui, th, &self.day) {
                        let step = if dir == DayClick::Next { 1 } else { -1 };
                        let o = self.offset;
                        self.jump(o + step);
                    }
                    ui.add_space(8.0);
                    let today = almanac::today();
                    let days = view_cal::next_days(self.day.date, 7);
                    if let Some(d) = view_cal::strip(ui, th, &days, today) {
                        self.jump_to(d);
                    }
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!("本月节气　{}", self.day.month_terms))
                                .size(th.fs_small)
                                .color(th.text_weak),
                        );
                    });
                }
                View::Month => {
                    self.month_head(ui, th, self.day.date);
                    ui.add_space(8.0);
                    let today = almanac::today();
                    let hit = view_cal::month_view(
                        ui,
                        th,
                        self.day.date.year(),
                        self.day.date.month(),
                        self.day.date,
                        today,
                    );
                    if let Some(d) = hit {
                        self.jump_to(d);
                        self.view = View::Cal;
                    }
                    ui.add_space(8.0);
                    let days = view_cal::next_days(self.day.date, 7);
                    if let Some(d) = view_cal::strip(ui, th, &days, today) {
                        self.jump_to(d);
                    }
                }
                View::Year => {
                    self.year_head(ui, th, self.day.date.year());
                    ui.add_space(8.0);
                    if let Some((y, m)) = view_cal::year_view(ui, th, self.day.date.year()) {
                        if let Some(d) = NaiveDate::from_ymd_opt(y, m, 1) {
                            self.jump_to(d);
                            self.view = View::Month;
                        }
                    }
                }
                View::Sign => self.sign_body(ui, th, now),
                View::Coin => view_coin::coin_body(ui, th, &mut self.coin, now),
            }
        });

        // ── 3. 十二时辰（0.5.6 只在状态条显示当前时辰，这里补一张明细）
        if self.view == View::Cal {
            ui.add_space(10.0);
            widgets::card(ui, th, |ui| {
                ui.horizontal(|ui| {
                    widgets::section(ui, th, "十二时辰");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        widgets::hint(ui, th, "吉＝六合/三合，凶＝相冲，余为平；只作提醒");
                    });
                });
                ui.add_space(6.0);
                view_cal::hours_row(ui, th, &self.day);
            });
        }

        // ── 4. 选签谱弹窗：放这一层统一画，日历/月历/签筒页点「签本」都能弹
        self.deck_window(ui.ctx(), th, body_w);
    }
}

/// 主色实心按钮（0.5.6 的「抽签」那个实心块）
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

/// 筒口列表（按签数排前 n 个）
fn top_tubes(n: usize) -> &'static [(&'static str, usize, usize)] {
    static CACHE: OnceLock<Vec<(&'static str, usize, usize)>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        let mut v: Vec<(&'static str, usize, usize)> = Vec::new();
        for d in signs::DECKS {
            match v.iter_mut().find(|(t, _, _)| *t == d.tube) {
                Some(slot) => {
                    slot.1 += 1;
                    slot.2 += d.signs.len();
                }
                None => v.push((d.tube, 1, d.signs.len())),
            }
        }
        // 圣母（第一套）固定排最前，其余按签数从多到少
        let head = v.iter().position(|(t, _, _)| *t == "圣母");
        let mut ordered: Vec<(&'static str, usize, usize)> = Vec::new();
        if let Some(i) = head {
            ordered.push(v.remove(i));
        }
        v.sort_by(|a, b| b.2.cmp(&a.2));
        ordered.extend(v);
        ordered
    });
    &all[..n.min(all.len())]
}

/// 全部筒口名，读配置时校验用
fn tube_names() -> &'static [&'static str] {
    static CACHE: OnceLock<Vec<&'static str>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut v: Vec<&'static str> = Vec::new();
        for d in signs::DECKS {
            if !v.contains(&d.tube) {
                v.push(d.tube);
            }
        }
        v
    })
}

/// 配置里的「套#号」拆回索引
fn parse_pick(pick: &str) -> Option<(usize, signs::Sign)> {
    let (key, no) = pick.split_once('#')?;
    let no: u16 = no.parse().ok()?;
    let d = signs::DECKS.iter().position(|d| d.key == key)?;
    let sign = *signs::DECKS[d].signs.iter().find(|s| s.no == no)?;
    Some((d, sign))
}

/// 今日签：按当天的日序号在该套里定，同一天开几次都是同一签
fn today_sign(deck: usize) -> signs::Sign {
    let ord = almanac::today().ordinal() as usize;
    let list = signs::DECKS[deck].signs;
    list[ord * 37 % list.len()]
}

/// 画那个小签筒。`phase` 有值时按它左右晃、签条各自抖。
fn draw_tube(ui: &mut egui::Ui, th: &Theme, phase: Option<f32>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(32.0, 40.0), egui::Sense::hover());
    let p = ui.painter();

    let wobble = match phase {
        Some(t) => {
            let damp = 1.0 - (t / SHAKE_SECS as f32).min(1.0) * 0.3;
            (t * 34.0).sin() * 3.2 * damp
        }
        None => 0.0,
    };
    let base = rect.translate(Vec2::new(wobble, 0.0));

    for i in 0..5 {
        let x = base.left() + 7.0 + i as f32 * 4.0;
        let jitter = match phase {
            Some(t) => (t * 26.0 + i as f32 * 1.7).sin() * 1.5,
            None => 0.0,
        };
        let top = base.top() + 2.0 + (i as f32 * 0.7);
        p.line_segment(
            [egui::pos2(x, base.top() + 15.0), egui::pos2(x + jitter, top)],
            egui::Stroke::new(2.0_f32, th.text_weak),
        );
    }

    let body = egui::Rect::from_min_max(
        egui::pos2(base.left() + 4.0, base.top() + 13.0),
        egui::pos2(base.right() - 4.0, base.bottom() - 1.0),
    );
    p.rect_filled(body, egui::CornerRadius::same(4), th.panel);
    p.rect_stroke(
        body,
        egui::CornerRadius::same(4),
        egui::Stroke::new(1.0_f32, th.line),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(body.left() + 1.0, body.top() - 1.0),
            egui::pos2(body.right() - 1.0, body.top() + 2.5),
        ),
        egui::CornerRadius::same(2),
        th.bg,
    );
    resp
}

/// 桌面入口
pub fn main_desktop() -> eframe::Result {
    app::run(spec(), |cc, store| boot(cc, store))
}

fn spec() -> WindowSpec {
    // 手机上按竖屏窄窗来；桌面还是 1040×940 那套
    if cfg!(target_os = "android") || std::env::var_os("FLH_SIZE").is_some() {
        WindowSpec::new(TITLE)
            .app_name(APP_NAME)
            .subtitle(SUBTITLE)
            .size(360.0, 640.0)
    } else {
        WindowSpec::new(TITLE)
            .app_name(APP_NAME)
            .subtitle(SUBTITLE)
            .size(1040.0, 940.0)
    }
}

/// 建界面：系统里找不到中文字体时（安卓基本都找不到），退到自带子集字体
fn boot(_cc: &eframe::CreationContext<'_>, store: &mut Store) -> Huangli {
    #[cfg(target_os = "android")]
    if fulu_ui::fonts::install_cjk(&_cc.egui_ctx).is_none() {
        let bytes: &[u8] = include_bytes!("../assets/fonts/NotoSansCJKsc-Subset.otf");
        let mut f = egui::FontDefinitions::default();
        let name = "cjk-bundled".to_owned();
        let mut data = egui::FontData::from_owned(bytes.to_vec());
        data.index = 0;
        f.font_data.insert(name.clone(), std::sync::Arc::new(data));
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            f.families.entry(fam).or_default().insert(0, name.clone());
        }
        _cc.egui_ctx.set_fonts(f);
    }
    Huangli::new(store)
}

/// 安卓入口：cargo-apk 的 NativeActivity 会调这个
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let _ = app::run_with(spec(), |cc, store| boot(cc, store), move |native| {
        native.renderer = eframe::Renderer::Glow;
        native.android_app = Some(app.clone());
        let vp = std::mem::take(&mut native.viewport);
        native.viewport = vp.with_title(TITLE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn decks_are_unique_and_complete() {
        let mut keys = HashSet::new();
        for d in signs::DECKS {
            assert!(keys.insert(d.key), "套签 key 重复：{}", d.key);
            assert!(!d.signs.is_empty(), "{} 没有签", d.name);
            assert!(!d.name.is_empty());
        }
        assert!(
            signs::DECKS.len() >= 70,
            "合辑套数不对：{}",
            signs::DECKS.len()
        );
        assert!(signs::total() >= 6000, "签数不对：{}", signs::total());
    }

    #[test]
    fn every_sign_has_number_palace_or_poem() {
        for d in signs::DECKS {
            for s in d.signs {
                assert!(s.no > 0, "{} 有签号 0", d.name);
                assert!(!s.poem.is_empty(), "{} 第 {} 签没有签诗", d.name, s.no);
            }
        }
    }

    #[test]
    fn pick_round_trips() {
        let d = signs::DECKS
            .iter()
            .position(|d| d.key == "guandi-quanzhou")
            .expect("应在最前面");
        let s = signs::DECKS[d].signs[0];
        let pick = format!("{}#{}", signs::DECKS[d].key, s.no);
        let (dd, ss) = parse_pick(&pick).expect("应能解析");
        assert_eq!(dd, d);
        assert_eq!(ss.no, s.no);
        assert!(parse_pick("no-such#1").is_none());
    }

    #[test]
    fn guandi_first_and_today_sign_inside_deck() {
        assert_eq!(signs::DECKS[0].key, "miaofeng-shengmu");
        assert!(signs::DECKS.iter().any(|d| d.key == "guandi-quanzhou"));
        for i in 0..signs::DECKS.len() {
            let s = today_sign(i);
            assert!(s.no > 0);
        }
    }

    #[test]
    fn tubes_group_and_top_is_sorted() {
        let top = top_tubes(8);
        assert!(!top.is_empty());
        assert_eq!(top[0].0, "圣母", "圣母筒口应排第一");
        // 第一位是钉住的，剩下按签数从多到少
        for w in top[1..].windows(2) {
            assert!(w[0].2 >= w[1].2, "筒口没按签数排序");
        }
        assert!(tube_names().contains(&"关帝"));
    }

    #[test]
    fn coin_tables_cover_every_throw() {
        // 六枚钱的 64 种结果都该落在六十四卦里，且查回来的卦与掷出来的爻一致
        let mut seen = HashSet::new();
        for mask in 0..64u32 {
            let faces: Vec<u8> = (0..6).map(|i| ((mask >> i) & 1) as u8).collect();
            let j = coin_data::jin_by_coins(&faces).expect("六爻应能查到卦");
            let back: Vec<u8> = j.lines.to_vec();
            assert_eq!(back, faces, "第 {} 卦爻序对不上（faces[0] 应为初爻）", j.no);
            seen.insert(j.no);
        }
        assert_eq!(seen.len(), 64, "六十四卦没铺满");

        // 校准一卦：山水蒙＝上艮下坎，初阴、二阳、三阴、四阴、五阴、上阳
        let meng: Vec<u8> = vec![0, 1, 0, 0, 0, 1];
        let j = coin_data::jin_by_coins(&meng).expect("蒙卦应查得到");
        assert_eq!(j.no, 4);
        assert_eq!(j.name, "山水蒙");
        assert_eq!(j.lines, [0, 1, 0, 0, 0, 1][..]);
        // 图上最上面一道是上爻（阳），最下面一道是初爻（阴）
        assert_eq!(j.lines[5], 1);
        assert_eq!(j.lines[0], 0);

        // 五枚钱的 32 种结果都该落在三十二课里
        let mut seen = HashSet::new();
        for mask in 0..32u32 {
            let faces: Vec<u8> = (0..5).map(|i| ((mask >> i) & 1) as u8).collect();
            let l = coin_data::ling_by_coins(&faces).expect("五枚应能查到课");
            seen.insert(l.no);
        }
        assert_eq!(seen.len(), 32, "三十二课没铺满");

        // 一览里点出来的谱也能查回同一卦／同一课
        for j in coin_data::JIN.iter() {
            let faces: Vec<u8> = j.lines.to_vec();
            assert_eq!(coin_data::jin_by_coins(&faces).map(|x| x.no), Some(j.no));
        }
        for l in coin_data::LING.iter() {
            let faces: Vec<u8> = l.hex.chars().map(|c| if c == '○' { 0 } else { 1 }).collect();
            assert_eq!(coin_data::ling_by_coins(&faces).map(|x| x.no), Some(l.no));
        }
    }

    #[test]
    fn view_and_clock_round_trip() {
        for v in [View::Year, View::Month, View::Cal, View::Sign, View::Coin] {
            assert_eq!(View::parse(v.id()), Some(v));
        }
        for c in ClockStyle::ALL {
            assert_eq!(ClockStyle::parse(c.id()), Some(c));
        }
    }
}

//! 福禄老黄历 —— 桌面端由 `main.rs` 调 `run_desktop()`，
//! 安卓端由 cargo-apk 的 NativeActivity 调 `android_main()`。

mod calendar;
mod chouqian;
mod clock;
mod eink;
#[allow(dead_code)]
mod extras;
mod lunar;
mod motion;
mod theme;

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Align2, FontData, FontDefinitions, FontFamily, RichText, Stroke};
use egui::CornerRadius;

use calendar::CalState;
use chrono::Datelike;
use theme as th;

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/msyhbd.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    let mut picked: Option<Vec<u8>> = candidates.iter().find_map(|p| std::fs::read(p).ok());
    // 安卓没有上述系统字体路径，用随包编译进去的中文子集字体。
    // 墨水屏版换成同一套字形的粗体子集：灰阶屏上细笔划会被刷新吃掉，粗一档才立得住。
    #[cfg(target_os = "android")]
    if picked.is_none() {
        picked = Some(if eink::on() {
            include_bytes!("../assets/fonts/NotoSansCJKsc-Bold-Subset.otf").to_vec()
        } else {
            include_bytes!("../assets/fonts/NotoSansCJKsc-Subset.otf").to_vec()
        });
    }
    if let Some(bytes) = picked {
        let mut data = FontData::from_owned(bytes);
        data.index = 0;
        let name = "cjk".to_owned();
        fonts.font_data.insert(name.clone(), Arc::new(data));
        for fam in [FontFamily::Proportional, FontFamily::Monospace] {
            if let Some(list) = fonts.families.get_mut(&fam) {
                list.insert(0, name.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
    th::apply(ctx);
}

/// `--theme=mojin` / `--theme mojin`，不传就沿用上次选择（首次为夜航墨蓝）
fn theme_from_args() -> Option<usize> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(rest) = a.strip_prefix("--theme=") {
            return th::by_id(rest.trim());
        }
        if a == "--theme" {
            return args.get(i + 1).and_then(|s| th::by_id(s.trim()));
        }
        i += 1;
    }
    None
}

struct AlmanacApp {
    st: CalState,
    /// 签筒
    qian: chouqian::QianState,
    /// 七日条缓存：(基准日, 数据)
    week: Option<(chrono::NaiveDate, Vec<extras::WeekItem>)>,
    /// 当月节气缓存：(年, 月, 数据)
    jq: Option<(i32, u32, Vec<String>)>,
}

/// lunar_rust 内置宜忌大表首次访问要解析约 1.3 s，放到后台线程做，
/// 完成前界面只显示加载提示，避免首帧卡死。
static WARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl AlmanacApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(i) = theme_from_args().or_else(th::load_saved) {
            th::set(i);
        }
        install_fonts(&cc.egui_ctx);
        let view = std::env::args()
            .skip(1)
            .find_map(|a| match a.trim_start_matches('-') {
                "year" | "年历" => Some("year"),
                "month" | "月历" => Some("month"),
                _ => None,
            })
            .unwrap_or("day");
        let mut st = CalState::default();
        st.open_with(view);

        // --qian=关帝 启动即抽一签（也方便截图核对）
        let mut qian = chouqian::QianState::default();
        if let Some(name) = std::env::args()
            .skip(1)
            .find_map(|a| a.strip_prefix("--qian=").map(|s| s.to_owned()))
        {
            if let Some(i) = chouqian::index_of(&name) {
                qian.cat = i;
            }
            qian.open = true; // 带了签就先进抽签模式
            qian.draw(&cc.egui_ctx);
        }

        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let _ = lunar::today(); // 触发一次大表解析
            WARMED.store(true, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });

        // 摇一摇守卫：墨水屏静帧不重绘，没人叫醒界面就不知道手机在摇。
        // 只在「开始摇」「停手」两个时刻各叫一两帧，摇的过程中不追帧——
        // 墨水屏每刷一次屏都是肉眼可见的闪，动画在那里是负分。
        {
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                let mut armed = false;
                loop {
                    std::thread::sleep(Duration::from_millis(80));
                    let s = motion::is_shaking();
                    if s && !armed {
                        armed = true;
                        ctx.request_repaint();
                    } else if !s && armed {
                        armed = false;
                        ctx.request_repaint();
                        std::thread::sleep(Duration::from_millis(200));
                        ctx.request_repaint();
                    }
                }
            });
        }

        Self {
            st,
            qian,
            week: None,
            jq: None,
        }
    }

    /// 窄屏专用：底部固定一栏主题胶囊（右对齐），不遮挡内容
    fn theme_pills_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, t) in th::ALL.iter().enumerate().rev() {
                    let on = i == th::index();
                    let mut text = RichText::new(t.name).size(9.5);
                    if on {
                        text = text.color(t.accent).strong();
                    } else {
                        text = text.color(th::dim());
                    }
                    if ui.selectable_label(on, text).clicked() && !on {
                        th::set(i);
                        th::apply(ui.ctx());
                        th::save();
                    }
                }
            });
        });
    }

    /// 右下角主题切换：点一下即换，选择记到 %APPDATA%\fululaohuangli\theme.txt
    fn theme_pills(&self, ctx: &egui::Context) {
        let w = ctx.content_rect().width();
        let tight = w < 520.0;
        egui::Area::new(egui::Id::unique("theme-pills"))
            .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-12.0, -8.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = if tight { 2.0 } else { 4.0 };
                    if w >= 620.0 {
                        ui.label(RichText::new("主题").size(10.0).color(th::dim()));
                    }
                    for (i, t) in th::ALL.iter().enumerate() {
                        let on = i == th::index();
                        let mut text = RichText::new(t.name).size(if tight { 9.0 } else { 10.0 });
                        if on {
                            text = text.color(t.accent).strong();
                        } else {
                            text = text.color(th::dim());
                        }
                        if ui.selectable_label(on, text).clicked() && !on {
                            th::set(i);
                            th::apply(ui.ctx());
                            th::save();
                        }
                    }
                });
            });
    }
}

impl eframe::App for AlmanacApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let c = th::cur().bg_top;
        [
            c.r() as f32 / 255.0,
            c.g() as f32 / 255.0,
            c.b() as f32 / 255.0,
            1.0,
        ]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let rect = ui.max_rect();
        th::background(ui.painter(), rect);

        if !WARMED.load(std::sync::atomic::Ordering::SeqCst) {
            ui.add_space(rect.height() * 0.42);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("福禄老黄历").size(24.0).strong().color(th::txt()));
                ui.add_space(8.0);
                ui.label(RichText::new("正在整理黄历数据…").size(12.0).color(th::muted()));
            });
            if !eink::on() {
                self.theme_pills(ui.ctx());
            }
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            return;
        }

        // 窄屏把主题条做成真正压在底部的固定栏，滚动区让出它的高度，
        // 不然主题胶囊会浮在七日条上面，点哪都串
        let bar = rect.width() < 470.0 && !eink::on();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(if bar {
                (rect.height() - 34.0 - safe_bottom()).max(180.0)
            } else {
                f32::INFINITY
            })
            .show(ui, |ui| {
            let pad = (rect.height() * 0.03).clamp(10.0, 26.0);
            // 手机是全屏（edge-to-edge）窗口，顶部要自己让出状态栏
            ui.add_space(safe_top());
            ui.add_space(pad * 0.6);
            // 视图内容高度差别很大，按估算给一点上下留白，避免日历视图下半屏空着
            let est = match self.st.view_of() {
                calendar::View::Day => 566.0,
                calendar::View::Month => 560.0,
                calendar::View::Year => 520.0,
            };
            let spare = (rect.height() - pad * 2.0 - 96.0 - est).max(0.0);
            ui.add_space((spare * 0.28).min(40.0));
            ui.vertical_centered(|ui| {
                // 上限 1120 只在大屏上起约束作用；窄屏必须跟着窗口走，
                // 否则 available_width 会一直报 1120，卡片和时钟都按 640 排，两侧被裁
                ui.set_max_width(rect.width().min(1120.0));
                ui.label(RichText::new("福禄老黄历").size(24.0).strong().color(th::txt()));
                ui.add_space(2.0);
                ui.label(
                    RichText::new("万年历 · 六十甲子 · 宜忌冲煞 · 六十一栏灵签")
                        .size(11.5)
                        .color(th::dim()),
                );
                ui.add_space(6.0);

                // 时间显示：本地时钟 + 时辰干支
                clock::hero(ui);

                ui.add_space(pad * 0.5);

                // 两种模式：
                //  · 日历模式（签筒收起）—— 顶栏左边是年历/月历/日历，右边一排签筒控件
                //  · 抽签模式（签筒展开）—— 日历主体整体收掉，签筒独占整张卡
                // 与上方时间条同宽（时钟卡 min(avail, 640)），上下一条竖列对齐；
                // 卡片自身左右内边距 18 + 1px 描边，所以内容宽要减掉
                let total = (ui.available_width() - 38.0).max(240.0).min(602.0);
                card().show(ui, |ui| {
                    ui.set_width(total);
                    // 摇一摇可以直接抽：没展开签筒时晃手机，自动进签筒再摇
                    if !self.qian.open && motion::is_shaking() {
                        self.qian.open = true;
                        self.qian.poke_shake();
                    }
                    if self.qian.open {
                        ui.horizontal(|ui| {
                            // 窄屏不再重复写「签筒」，把宽度让给右侧控件
                            if !narrow(ui) {
                                ui.label(
                                    RichText::new("签筒")
                                        .size(14.0)
                                        .strong()
                                        .color(th::txt()),
                                );
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    self.qian.top_bar(ui);
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(6.0);

                        ui.vertical_centered(|ui| {
                            ui.set_max_width(total);
                            let top = ui.cursor().top();
                            // 一直铺到卡片底部（底部给主题条留位）
                            let qh = (rect.bottom() - top - 58.0).clamp(300.0, 900.0);
                            self.qian.body(ui, qh, true);
                        });
                    } else {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        self.st.header_ui(ui, |ui| {
                            self.qian.top_bar(ui);
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(6.0);

                        ui.vertical_centered(|ui| {
                            ui.set_max_width(total);
                            self.st.body_ui(ui);
                        });

                        // 未来七日条 + 当月节气（只在日历模式出现，签筒模式让位给签文）
                        ui.add_space(10.0);
                        let today = chrono::Local::now().date_naive();
                        if self.week.as_ref().map(|(d, _)| *d) != Some(today) {
                            self.week = Some((today, extras::week_items(today)));
                        }
                        if self
                            .jq
                            .as_ref()
                            .map(|(y, m, _)| (*y, *m))
                            != Some((today.year(), today.month()))
                        {
                            self.jq = Some((
                                today.year(),
                                today.month(),
                                extras::month_jieqi_items(today.year(), today.month()),
                            ));
                        }
                        let week = self.week.as_ref().map(|(_, w)| w.clone()).unwrap_or_default();
                        let jq = self.jq.as_ref().map(|(_, _, j)| j.clone()).unwrap_or_default();
                        ui.vertical_centered(|ui| {
                            ui.set_max_width(total);
                            extras::week_strip(ui, &week);
                            ui.add_space(6.0);
                            extras::month_jieqi(ui, &jq);
                        });

                    }
                });
                if narrow(ui) {
                    ui.add_space(6.0);
                }
            });
            });

        // 底部：左侧时钟摘要，右下角换主题（窄窗口下省掉摘要，避免和主题条打架）
        if rect.width() >= 640.0 {
            ui.painter().text(
                egui::pos2(rect.left() + 14.0, rect.bottom() - 10.0),
                Align2::LEFT_BOTTOM,
                clock::footnote(),
                egui::FontId::proportional(10.0),
                th::dim(),
            );
        }
        if bar {
            self.theme_pills_bar(ui);
        } else if !eink::on() {
            self.theme_pills(ui.ctx());
        }

        // 秒数要走字，250 ms 一帧足够，也不至于空转；
        // 墨水屏只在「分」跳变时刷一帧，静帧一律不重绘
        let gap = if eink::on() {
            eink::repaint_gap()
        } else {
            Duration::from_millis(250)
        };
        ui.ctx().request_repaint_after(gap);
    }
}

/// 自检：量化「日历视图一帧」的计算成本（结果写到 selfcheck.txt）
fn selfcheck() {
    use std::time::Instant;
    let mut out = String::new();
    let today = chrono::Local::now().date_naive();

    let t = Instant::now();
    let _ = lunar::today();
    out.push_str(&format!("首次解析宜忌大表      {:>8.1} ms\n", t.elapsed().as_secs_f64() * 1000.0));

    let n = 20;
    let t = Instant::now();
    for _ in 0..n {
        let _ = lunar::of(today);
    }
    out.push_str(&format!("单日 lunar::of        {:>8.2} ms\n", t.elapsed().as_secs_f64() * 1000.0 / n as f64));

    let t = Instant::now();
    for _ in 0..n {
        let _ = extras::week_items(today);
    }
    out.push_str(&format!("七日条（7 天）        {:>8.2} ms\n", t.elapsed().as_secs_f64() * 1000.0 / n as f64));

    let t = Instant::now();
    for _ in 0..n {
        let _ = extras::month_jieqi_items(today.year(), today.month());
    }
    out.push_str(&format!("当月节气（31 天）     {:>8.2} ms\n", t.elapsed().as_secs_f64() * 1000.0 / n as f64));

    let t = Instant::now();
    for _ in 0..n {
        let _ = clock::now();
    }
    out.push_str(&format!("时钟取数              {:>8.2} ms\n", t.elapsed().as_secs_f64() * 1000.0 / n as f64));

    // 抽取若干日期做数据核对
    for (y, m, d) in [(2026, 12, 13), (2026, 1, 5), (2027, 6, 20), (1990, 3, 8)] {
        if let Some(day) = chrono::NaiveDate::from_ymd_opt(y, m, d) {
            let l = lunar::of(day);
            out.push_str(&format!(
                "\n{} {} {} | 宜 {}\n                忌 {}\n",
                l.date, l.day_gz, l.lunar, l.yi, l.ji
            ));
        }
    }

    let p = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("selfcheck.txt")))
        .unwrap_or_else(|| std::path::PathBuf::from("selfcheck.txt"));
    let _ = std::fs::write(p, out);
}

/// 窄屏（手机竖屏约 360 逻辑点）判定：导航、日历网格、宜忌都要换一套排法
pub(crate) fn narrow(ui: &egui::Ui) -> bool {
    ui.available_width() < 470.0
}

/// 状态栏留白：安卓全屏窗口里标题会被状态栏压住，桌面上不需要
fn safe_top() -> f32 {
    if cfg!(target_os = "android") { 30.0 } else { 0.0 }
}

/// 底部手势条留白，别让主题胶囊贴到系统手势区
fn safe_bottom() -> f32 {
    if cfg!(target_os = "android") { 16.0 } else { 0.0 }
}

/// 统一的卡片外观：日历与签筒共用
fn card() -> egui::Frame {
    if eink::on() {
        // 墨水屏：白卡片 + 实描边，圆角收小，别让柔光边糊成一圈灰
        return egui::Frame::new()
            .fill(egui::Color32::WHITE)
            .stroke(Stroke::new(1.6, th::card_stroke()))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(18, 16));
    }
    egui::Frame::new()
        .fill(th::ink(10))
        .stroke(Stroke::new(1.0, th::card_stroke()))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(18, 16))
}

/// 桌面入口：`--chouqian-check` / `--selfcheck` 两个自检参数只在桌面上有意义
pub fn run_desktop() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--chouqian-check") {
        let p = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("chouqian_check.txt")))
            .unwrap_or_else(|| std::path::PathBuf::from("chouqian_check.txt"));
        let txt = chouqian::check_text();
        let _ = std::fs::write(&p, &txt);
        println!("{txt}");
        return Ok(());
    }
    if std::env::args().any(|a| a == "--selfcheck") {
        selfcheck();
        return Ok(());
    }
    // 调试用：FLH_SIZE=360x800 指定窗口逻辑尺寸（在 360×800 这种手机尺寸下核对布局）
    let (mut w, mut h) = (1240.0_f32, 980.0_f32);
    let mut min = (1020.0_f32, 700.0_f32);
    if let Ok(s) = std::env::var("FLH_SIZE") {
        if let Some((a, b)) = s.split_once('x') {
            if let (Ok(a), Ok(b)) = (a.parse::<f32>(), b.parse::<f32>()) {
                w = a;
                h = b;
                min = (a, b);
            }
        }
    }
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([w, h])
            .with_min_inner_size([min.0, min.1])
            .with_title("福禄老黄历"),
        ..Default::default()
    };
    eframe::run_native(
        "福禄老黄历",
        opts,
        Box::new(|cc| Ok(Box::new(AlmanacApp::new(cc)))),
    )
}

/// 安卓入口：cargo-apk 生成的 NativeActivity 会调这个符号。
/// 先把 HOME 指到应用私有目录，主题 / 时钟配色的保存才能落盘。
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        // SAFETY: 在窗口/其它线程启动前设置环境变量，此时没有并发读取
        unsafe { std::env::set_var("HOME", dir) };
    }
    // 摇一摇：后台读加速度计（父线程先起，不挡窗口）
    motion::start();
    let opts = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "福禄老黄历",
        opts,
        Box::new(|cc| Ok(Box::new(AlmanacApp::new(cc)))),
    );
}
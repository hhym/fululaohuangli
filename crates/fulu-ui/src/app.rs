//! 应用外壳：标题区 + 内容区 + 底部状态栏（配色点、深浅切换、持久化）。
//!
//! 业务代码只实现 [`FuluApp`] 的 `body`，其余窗口、主题、配置、字体全套由外壳负责。
//!
//! 命令行（都从 `std::env::args()` 读）：
//!
//! ```text
//! --theme=青霓        启动配色（也认 id / 下标）
//! --mode=light        深浅模式
//! --set key=value     覆盖任意配置项，可多次
//! --dump              打印配置后退出
//! --version           打印版本后退出
//! ```

use egui::{Color32, RichText, Sense, Ui, Vec2, ViewportBuilder};

use crate::store::Store;
use crate::theme::{Mode, Theme, ThemeState};
use crate::{fonts, widgets, APP_NAME, VERSION};

/// 窗口规格。
#[derive(Clone, Debug)]
pub struct WindowSpec {
    pub app_name: String,
    pub title: String,
    pub subtitle: String,
    pub size: Vec2,
    pub min_size: Vec2,
    /// UI 缩放，高分屏可给 1.15~1.4
    pub zoom: f32,
}

impl WindowSpec {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            app_name: APP_NAME.to_string(),
            title: title.into(),
            subtitle: String::new(),
            size: Vec2::new(940.0, 760.0),
            min_size: Vec2::new(620.0, 480.0),
            zoom: 1.0,
        }
    }

    pub fn app_name(mut self, v: impl Into<String>) -> Self {
        self.app_name = v.into();
        self
    }

    pub fn subtitle(mut self, v: impl Into<String>) -> Self {
        self.subtitle = v.into();
        self
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = Vec2::new(w, h);
        self
    }

    pub fn zoom(mut self, z: f32) -> Self {
        self.zoom = z;
        self
    }
}

/// 命令行参数解析结果。
#[derive(Clone, Debug, Default)]
pub struct RunArgs {
    pub sets: Vec<(String, String)>,
    pub dump: bool,
    pub version: bool,
}

impl RunArgs {
    pub fn parse() -> Self {
        Self::from_iter(std::env::args().skip(1))
    }

    pub fn from_iter<I: IntoIterator<Item = String>>(it: I) -> Self {
        let mut a = RunArgs::default();
        let v: Vec<String> = it.into_iter().collect();
        let mut i = 0;
        while i < v.len() {
            let s = &v[i];
            if let Some(kv) = s.strip_prefix("--set=") {
                if let Some((k, val)) = kv.split_once('=') {
                    a.sets.push((k.to_string(), val.to_string()));
                }
            } else if s == "--set" {
                if let Some(kv) = v.get(i + 1).and_then(|n| n.split_once('=')) {
                    a.sets.push((kv.0.to_string(), kv.1.to_string()));
                    i += 1;
                }
            } else if s == "--dump" {
                a.dump = true;
            } else if s == "--version" || s == "-V" {
                a.version = true;
            } else if let Some(x) = s.strip_prefix("--theme=") {
                a.sets.push(("theme.palette".into(), x.to_string()));
            } else if let Some(x) = s.strip_prefix("--mode=") {
                a.sets.push(("theme.mode".into(), x.to_string()));
            }
            i += 1;
        }
        a
    }

    /// 把 `--set` 应用到 store，并返回是否改动了主题相关项。
    pub fn apply(&self, store: &mut Store) -> bool {
        let mut touched_theme = false;
        for (k, v) in &self.sets {
            store.set(k.as_str(), v.clone());
            if k.starts_with("theme.") {
                touched_theme = true;
            }
        }
        touched_theme
    }
}

/// 业务应用要实现的唯一 trait。
pub trait FuluApp {
    /// 大标题
    fn title(&self) -> &str;
    /// 卡片右侧的小字说明，可空
    fn subline(&self, _th: &Theme) -> String {
        String::new()
    }
    /// 主题状态（外壳会改它的 index/mode）
    fn theme_state(&mut self) -> &mut ThemeState;
    /// 内容区。`ui` 已经在一个纵向滚动区里。
    fn body(&mut self, ui: &mut Ui, th: &Theme);
    /// 底部状态栏右侧文字
    fn status_right(&self) -> Option<String> {
        None
    }
    /// 底部状态栏左侧文字（时间、时辰、值神这类），给了就顶掉默认的色点行左边
    fn footer_left(&self) -> Option<String> {
        None
    }
    /// 底部改用「主题名」切换而不是色点。返回 (配色下标, 显示名)；
    /// 返回空则退回色点样式（其它项目的默认观感不受影响）。
    fn footer_themes(&self) -> Vec<(usize, String)> {
        Vec::new()
    }
    /// 业务自己的配置项，外壳每帧会来取一次（值没变就不会写盘）
    fn save_settings(&self, _store: &mut Store) {}
    /// 想按固定间隔刷新（时钟这类）就返回间隔；`None` 表示只在有输入时重绘
    fn repaint_after(&self) -> Option<std::time::Duration> {
        None
    }
    /// 主题变了（要重排布局/重绘贴图时用）
    fn on_theme_changed(&mut self) {}
    /// 界面锁死浅色：墨水屏这种没有灰阶反转的屏，底部不给深浅开关
    fn light_locked(&self) -> bool {
        false
    }
}

struct Shell<A: FuluApp> {
    spec: WindowSpec,
    app: A,
    store: Store,
    font: Option<String>,
    /// 上一帧的主题快照，`clear_color` 只拿得到 `&self`，用它取窗口底色
    snapshot: ThemeState,
    /// 首帧校尺寸/居中只做一次
    sized: bool,
}

impl<A: FuluApp> Shell<A> {
    /// 把主题和业务配置写回磁盘。`Store` 只在值真变了的时候才写。
    fn persist(&mut self) {
        self.app.theme_state().save(&mut self.store);
        self.app.save_settings(&mut self.store);
        let _ = self.store.flush();
    }
}

impl<A: FuluApp> eframe::App for Shell<A> {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.snapshot.theme().bg.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 首帧把尺寸与位置钉死：创建阶段的 InnerSize 指令在某些显示环境下会被吃掉，
        // 表现为每次启动窗口高度都不一样。安卓窗口是系统给的整屏，别去改它。
        #[cfg(target_os = "android")]
        let _ = &mut self.sized;
        #[cfg(not(target_os = "android"))]
        if !self.sized {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(self.spec.size));
            // egui 0.32 没有 Center 指令，自己按显示器尺寸算一次位置
            if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
                let p = ((m.x - self.spec.size.x) * 0.5).max(0.0);
                let q = ((m.y - self.spec.size.y) * 0.5).max(0.0);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(p, q)));
            }
            self.sized = true;
            ctx.request_repaint();
        }

        let mut ts = self.app.theme_state().clone();
        let th = ts.theme();
        self.snapshot = ts.clone();

        // 背景
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background()).rect_filled(
            screen,
            egui::CornerRadius::ZERO,
            th.bg,
        );
        apply_style(ctx, &th);

        let mut changed = false;
        let narrow_hint = ctx.screen_rect().width() < 470.0;

        egui::CentralPanel::default()
            .frame({
                let mx = if narrow_hint { 10 } else { 18 };
                let my = if narrow_hint { 8 } else { 14 };
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin {
                        left: mx,
                        right: mx,
                        top: my + top_inset(),
                        bottom: my,
                    })
            })
            .show(ctx, |ui| {
                let narrow = ui.available_width() < 470.0;
                // ── 标题区（窄屏收小，别把内容区挤掉）
                ui.vertical_centered(|ui| {
                    ui.add_space(if narrow { 0.0 } else { 2.0 });
                    let tsize = if narrow { th.fs_title * 0.74 } else { th.fs_title };
                    ui.label(RichText::new(self.app.title()).size(tsize).color(th.text).strong());
                    let spec_sub = &self.spec.subtitle;
                    let sub = if spec_sub.is_empty() { self.app.subline(&th) } else { spec_sub.clone() };
                    if !sub.is_empty() {
                        let ssize = if narrow { (th.fs_small * 0.86).max(9.0) } else { th.fs_small };
                        ui.label(RichText::new(sub).size(ssize).color(th.text_weak));
                    }
                });
                ui.add_space(if narrow { 4.0 } else { 10.0 });

                // ── 内容区
                // 给底部状态条留出固定高度，否则滚动区会把它顶出窗口
                let footer_h = if narrow { 102.0 } else { 42.0 };
                let body_h = (ui.available_height() - footer_h).max(120.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(body_h)
                    .show(ui, |ui| {
                        self.app.body(ui, &th);
                    });

                // ── 底部：配色点 + 模式切换 + 状态
                ui.add_space(6.0);
                widgets::divider(ui, &th);
                ui.add_space(4.0);
                if narrow {
                    // 窄屏：上行状态 + 深浅，下行主题名（三枚一行，两行铺满）
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if let Some(txt) = self.app.footer_left() {
                            ui.label(RichText::new(txt).size(th.fs_small * 0.9).color(th.text_dim));
                        }
                        let on = ts.mode == Mode::Light;
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.app.light_locked() {
                                // 墨屏锁浅色：只报状态，不给点
                                if widgets::chip(ui, &th, "浅色", true).clicked() {
                                    ts.mode = Mode::Light;
                                    changed = true;
                                }
                            } else if widgets::chip(ui, &th, if on { "浅色" } else { "深色" }, on)
                                .clicked()
                            {
                                ts.mode = ts.mode.toggled();
                                changed = true;
                            }
                        });
                    });
                    let names = self.app.footer_themes();
                    for (row, part) in names.chunks(3).enumerate() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if row == 0 {
                                ui.label(RichText::new("主题").size(th.fs_small * 0.9).color(th.text_weak));
                            }
                            for (idx, name) in part {
                                if widgets::chip(ui, &th, name, ts.index == *idx).clicked() {
                                    ts.index = *idx;
                                    changed = true;
                                }
                            }
                        });
                    }
                    if changed {
                        *self.app.theme_state() = ts.clone();
                        self.app.on_theme_changed();
                        ctx.request_repaint();
                    }
                    self.persist();
                    return;
                }
                ui.horizontal(|ui| {
                    if let Some(txt) = self.app.footer_left() {
                        ui.label(RichText::new(txt).size(th.fs_small).color(th.text_dim));
                        ui.add_space(10.0);
                    }
                    let names = self.app.footer_themes();
                    if !names.is_empty() {
                        // 名称式：右对齐「主题 + 六个配色名 + 深浅」
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let on = ts.mode == Mode::Light;
                            if self.app.light_locked() {
                                if widgets::chip(ui, &th, "浅色", true).clicked() {
                                    ts.mode = Mode::Light;
                                    changed = true;
                                }
                            } else if widgets::chip(ui, &th, if on { "浅色" } else { "深色" }, on)
                                .clicked()
                            {
                                ts.mode = ts.mode.toggled();
                                changed = true;
                            }
                            for (idx, name) in names.iter().rev() {
                                if widgets::chip(ui, &th, name, ts.index == *idx).clicked() {
                                    ts.index = *idx;
                                    changed = true;
                                }
                            }
                            ui.label(RichText::new("主题").size(th.fs_small).color(th.text_weak));
                        });
                    } else {
                        if let Some(i) = widgets::palette_dots(ui, &th, ts.index) {
                            ts.index = i;
                            changed = true;
                        }
                        ui.add_space(8.0);
                        let on = ts.mode == Mode::Light;
                        if widgets::chip(ui, &th, if on { "浅色" } else { "深色" }, on).clicked() {
                            ts.mode = ts.mode.toggled();
                            changed = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(txt) = self.app.status_right() {
                                ui.label(RichText::new(txt).size(th.fs_small).color(th.text_weak));
                            }
                            ui.label(
                                RichText::new(ts.title())
                                    .size(th.fs_small)
                                    .color(th.text_dim),
                            );
                            if let Some(f) = &self.font {
                                ui.label(RichText::new(f).size(11.0).color(th.text_weak));
                            }
                        });
                    }
                });
            });

        if changed {
            *self.app.theme_state() = ts;
            self.app.on_theme_changed();
            ctx.request_repaint();
        }
        if let Some(d) = self.app.repaint_after() {
            ctx.request_repaint_after(d);
        }
        self.persist();
    }
}

/// 把主题映射成 egui 的 Visuals，让默认控件也协调。
fn apply_style(ctx: &egui::Context, th: &Theme) {
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    v.dark_mode = th.mode == Mode::Dark;
    v.panel_fill = th.bg;
    v.window_fill = th.card;
    v.extreme_bg_color = th.panel;
    v.window_stroke = egui::Stroke::new(1.0_f32, th.line);
    v.override_text_color = Some(th.text);
    v.selection.bg_fill = th.tint(70);
    v.selection.stroke = egui::Stroke::new(1.0_f32, th.primary);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, th.line);
    v.hyperlink_color = th.primary;

    // 默认控件（button / checkbox / combo 等）也跟着主题走，
    // 否则浅色模式下会出现「深灰底 + 深灰字」的按钮。
    let r = egui::CornerRadius::same(8);
    v.widgets.inactive.weak_bg_fill = th.panel;
    v.widgets.inactive.bg_fill = th.panel;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, th.line);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.4_f32, th.text_dim);
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.weak_bg_fill = th.tint(52);
    v.widgets.hovered.bg_fill = th.tint(52);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, th.primary);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.4_f32, th.primary);
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.weak_bg_fill = th.tint(84);
    v.widgets.active.bg_fill = th.tint(84);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, th.accent);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.4_f32, th.text);
    v.widgets.active.corner_radius = r;
    v.widgets.open = v.widgets.active;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(8.0, 3.0);
    ctx.set_style(style);
}

/// 顶部安全边（逻辑点）。
///
/// 安卓上窗口就是整屏，状态栏是盖在内容上面的一层，顶上的标题会被压掉半行，
/// 所以安卓默认让出状态栏那条（720×1280/320dpi 上是 48px = 24 逻辑点）。
/// 桌面端为 0；真机上想再抬高/压低，用 `FLH_TOP` 覆盖（单位逻辑点）。
fn top_inset() -> i8 {
    if let Some(v) = std::env::var("FLH_TOP")
        .ok()
        .and_then(|s| s.trim().parse::<i8>().ok())
    {
        return v.max(0);
    }
    if cfg!(target_os = "android") {
        24
    } else {
        0
    }
}

/// 启动应用。
pub fn run<A, F>(spec: WindowSpec, make: F) -> eframe::Result
where
    A: FuluApp + 'static,
    F: Fn(&eframe::CreationContext<'_>, &mut Store) -> A + 'static,
{
    run_with(spec, make, |_| {})
}

/// 启动应用，并允许最后改一遍 `NativeOptions`（安卓要把 AndroidApp 句柄塞进去）。
pub fn run_with<A, F, T>(spec: WindowSpec, make: F, tune: T) -> eframe::Result
where
    A: FuluApp + 'static,
    F: Fn(&eframe::CreationContext<'_>, &mut Store) -> A + 'static,
    T: Fn(&mut eframe::NativeOptions),
{
    let args = RunArgs::parse();
    // 调试/手机模拟：FLH_SIZE=360x640 直接改窗口尺寸，省得为窄屏另编一份
    let mut spec = spec;
    if let Some(v) = std::env::var("FLH_SIZE").ok().and_then(|v| {
        let (w, h) = v.split_once(['x', 'X', '*'])?;
        Some(Vec2::new(w.trim().parse().ok()?, h.trim().parse().ok()?))
    }) {
        spec.size = v;
        spec.min_size = Vec2::new(300.0, 420.0);
    }
    let mut store = Store::load(&spec.app_name);

    if args.version {
        println!("{} {} (fulu-ui {})", spec.title, env!("CARGO_PKG_VERSION"), VERSION);
        return Ok(());
    }
    if args.apply(&mut store) {
        let _ = store.flush();
    }
    if args.dump {
        for (k, v) in store.iter() {
            println!("{k}={v}");
        }
        println!("config={}", store.path().display());
        return Ok(());
    }

    let make_viewport = || {
        ViewportBuilder::default()
            .with_title(spec.title.clone())
            .with_inner_size(spec.size)
            .with_min_inner_size(spec.min_size)
    };

    // 先用 OpenGL（glow）；老显卡驱动没 WGL ES 扩展时自动退到 wgpu（DX12/软件光栅）。
    // 安卓只有一个原生窗口、事件循环只能建一次，失败就失败，不能重来。
    let result = launch(&spec, eframe::Renderer::Glow, make_viewport(), &make, &tune);
    #[cfg(not(target_os = "android"))]
    let result = match result {
        Err(err) => {
            eprintln!("[fulu-ui] glow 后端起不来（{err}），改用 wgpu 重试");
            launch(&spec, eframe::Renderer::Wgpu, make_viewport(), &make, &tune)
        }
        ok => ok,
    };
    result
}

/// 用指定渲染后端跑一次。glow 失败时整个闭包会被丢弃，所以 store 由调用方给。
fn launch<A, F, T>(
    spec: &WindowSpec,
    renderer: eframe::Renderer,
    viewport: ViewportBuilder,
    make: &F,
    tune: &T,
) -> eframe::Result
where
    A: FuluApp + 'static,
    F: Fn(&eframe::CreationContext<'_>, &mut Store) -> A + 'static,
    T: Fn(&mut eframe::NativeOptions),
{
    let mut native = eframe::NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };
    tune(&mut native);
    let spec = spec.clone();
    let title = spec.title.clone();
    let mut store = Store::load(&spec.app_name);
    eframe::run_native(
        &title,
        native,
        Box::new(move |cc| {
            let font = fonts::install_cjk(&cc.egui_ctx);
            // 某些虚拟显示/远程桌面会把窗口高度撑到 i16 上限（32767），
            // 这里量一次实际像素比与显示器尺寸，再主动下发一次尺寸指令修正。
            let ppp = cc.egui_ctx.pixels_per_point();
            let mon = cc.egui_ctx.input(|i| i.viewport().monitor_size);
            eprintln!("[fulu-ui] ppp={ppp} monitor={mon:?} spec={:?}", spec.size);
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(spec.size));
            if spec.zoom != 1.0 {
                fonts::set_zoom(&cc.egui_ctx, spec.zoom);
            }
            let font_label = font.as_ref().map(|f| f.name.clone());
            let mut app = make(cc, &mut store);
            let snapshot = app.theme_state().clone();
            let mut shell = Shell { spec, app, store, font: font_label, snapshot, sized: false };
            // 首次进来就把主题写回配置，保证下次启动一致
            shell.persist();
            Ok(Box::new(shell))
        }),
    )
}

/// 空交互占位，避免未用告警。
#[allow(dead_code)]
fn _unused(ui: &mut Ui) {
    ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette;

    #[test]
    fn parse_args() {
        let a = RunArgs::from_iter(
            ["--theme=青霓", "--mode=light", "--set", "clock.style=flip", "--version"]
                .iter()
                .map(|s| s.to_string()),
        );
        assert_eq!(a.sets.len(), 3);
        assert!(a.version);
        assert_eq!(a.sets[2].0, "clock.style");
    }

    #[test]
    fn palette_arg_is_known() {
        let a = RunArgs::from_iter(["--theme=qingni".to_string()]);
        assert_eq!(palette::index_of(&a.sets[0].1), Some(2));
    }
}

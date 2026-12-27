//! 福禄桌面框架（fulu-ui）
//!
//! 把「福禄老黄历 / 葫芦音乐」这类 Rust + egui 桌面应用里反复出现的东西抽成一层底座：
//!
//! - [`theme`] ── 深浅两种模式 × 一组配色板，按底色亮度自动推导卡片/描边/次级文字色
//! - [`widgets`] ── 卡片、胶囊按钮、色点、分栏标题、键值行、分隔线
//! - [`store`] ── 纯文本 kv 持久化（原子写入，命令行可覆盖）
//! - [`fonts`] ── 系统中文字体探测与安装（不做这步中文全是豆腐块）
//! - [`data`] ── 编译期内嵌的分隔符数据表（`include_str!` + 解析）
//! - [`app`] ── 应用外壳：标题区、内容区、底部状态栏与配色切换条
//!
//! 用法见 `crates/fulu-demo`，最小骨架是：
//!
//! ```no_run
//! use fulu_ui::prelude::*;
//!
//! struct MyApp {
//!     theme: ThemeState,
//! }
//!
//! impl FuluApp for MyApp {
//!     fn title(&self) -> &str {
//!         "我的应用"
//!     }
//!     fn theme_state(&mut self) -> &mut ThemeState {
//!         &mut self.theme
//!     }
//!     fn body(&mut self, ui: &mut egui::Ui, th: &Theme) {
//!         widgets::card(ui, th, |ui| {
//!             ui.label(egui::RichText::new("你好").size(th.fs_title).color(th.text));
//!         });
//!     }
//! }
//!
//! fn main() -> eframe::Result {
//!     let spec = WindowSpec::new("我的应用").app_name("my-app");
//!     app::run(spec, |_cc, store| MyApp { theme: ThemeState::load(store) })
//! }
//! ```

pub mod app;
pub mod data;
pub mod fonts;
pub mod palette;
pub mod store;
pub mod theme;
pub mod util;
pub mod widgets;

/// 常用导出的合集，`use fulu_ui::prelude::*;`
pub mod prelude {
    pub use crate::app::{self, FuluApp, RunArgs, WindowSpec};
    pub use crate::data::Table;
    pub use crate::palette::{self, Palette, PALETTES};
    pub use crate::store::Store;
    pub use crate::theme::{Mode, Theme, ThemeState};
    pub use crate::util;
    pub use crate::widgets;
    pub use egui::{Color32, RichText, Vec2};
}

/// 框架自身版本，状态栏与 `--version` 用。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 应用名，作为配置文件目录名。改成自己项目名即可。
pub const APP_NAME: &str = "fulu-app";

/// 窄屏判定：手机竖屏（约 360 逻辑点）走一套更紧凑的排版。
/// 阈值取 470：桌面窗口最小宽 620，不会误判。
pub fn narrow(ui: &egui::Ui) -> bool {
    ui.available_width() < 470.0
}

/// 一行控件；`wrap` 为真时用可换行的横排（窄屏用），否则普通单行横排。
pub fn row(ui: &mut egui::Ui, wrap: bool, add: impl FnOnce(&mut egui::Ui)) {
    if wrap {
        ui.horizontal_wrapped(|ui| add(ui));
    } else {
        ui.horizontal(|ui| add(ui));
    }
}

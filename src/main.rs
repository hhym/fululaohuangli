#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! 桌面可执行文件入口；应用本体在 `lib.rs`，安卓走 cargo-apk 的 `android_main`。

fn main() -> eframe::Result<()> {
    fululaohuangli::run_desktop()
}

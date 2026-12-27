//! 桌面可执行入口：安卓走 lib 里的 `android_main`，桌面走这里。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    fulu_huangli::main_desktop()
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calendar;
mod extras;
mod lunar;
mod theme;

use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke,
};
use egui::CornerRadius;

use calendar::CalState;
use chrono::Datelike;
use theme::{ACCENT, DIM, MUTED, TXT};

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/msyhbd.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/simsun.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut data = FontData::from_owned(bytes);
            data.index = 0;
            let name = "cjk".to_owned();
            fonts.font_data.insert(name.clone(), Arc::new(data));
            for fam in [FontFamily::Proportional, FontFamily::Monospace] {
                if let Some(list) = fonts.families.get_mut(&fam) {
                    list.insert(0, name.clone());
                }
            }
            break;
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(9, 17, 40);
    visuals.window_fill = Color32::from_rgb(15, 24, 50);
    visuals.extreme_bg_color = Color32::from_rgb(9, 15, 34);
    visuals.widgets.noninteractive.bg_stroke.color = Color32::from_rgba_unmultiplied(255, 255, 255, 30);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals(visuals);
}

struct AlmanacApp {
    st: CalState,
}

impl AlmanacApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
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
        Self { st }
    }
}

impl eframe::App for AlmanacApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let c = theme::BG_TOP;
        [
            c.r() as f32 / 255.0,
            c.g() as f32 / 255.0,
            c.b() as f32 / 255.0,
            1.0,
        ]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let rect = ui.max_rect();
        theme::background(ui.painter(), rect);

        let pad = (rect.height() * 0.03).clamp(10.0, 26.0);
        ui.add_space(pad);
        // 视图内容高度差别很大，按估算给一点上下留白，避免日历视图下半屏空着
        let est = match self.st.view_of() {
            calendar::View::Day => 250.0,
            calendar::View::Month => 470.0,
            calendar::View::Year => 430.0,
        };
        let spare = (rect.height() - pad * 2.0 - 96.0 - est).max(0.0);
        ui.add_space((spare * 0.32).min(72.0));
        ui.vertical_centered(|ui| {
            ui.set_max_width(760.0);
            ui.label(RichText::new("福禄老黄历").size(26.0).strong().color(TXT));
            ui.add_space(2.0);
            ui.label(RichText::new("万年历 · 六十甲子 · 宜忌冲煞").size(11.5).color(DIM));
            ui.add_space(pad * 0.7);

            let frame = egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 10))
                .stroke(Stroke::new(1.0, theme::card_stroke()))
                .corner_radius(CornerRadius::same(16))
                .inner_margin(egui::Margin::symmetric(18, 16));
            frame.show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let w = ui.available_width().min(620.0);
                    ui.set_min_width(w);
                    ui.set_max_width(w);
                    self.st.ui(ui);
                });
            });

            // 日历视图内容短，用未来七日 + 当月节气把下半屏填起来
            if matches!(self.st.view_of(), calendar::View::Day) {
                ui.add_space(12.0);
                let today = chrono::Local::now().date_naive();
                ui.vertical_centered(|ui| {
                    ui.set_max_width(656.0);
                    extras::week_strip(ui, today);
                    ui.add_space(8.0);
                    extras::month_jieqi(ui, today.year(), today.month());
                });
            }
        });

        // 底部脚注
        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() - 8.0),
            egui::Align2::CENTER_BOTTOM,
            "干支 · 节气 · 建除 · 星宿 · 彭祖百忌",
            egui::FontId::proportional(10.0),
            DIM,
        );
        let _ = (ACCENT, MUTED);
    }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 680.0])
            .with_min_inner_size([520.0, 560.0])
            .with_title("福禄老黄历"),
        ..Default::default()
    };
    eframe::run_native(
        "福禄老黄历",
        opts,
        Box::new(|cc| Ok(Box::new(AlmanacApp::new(cc)))),
    )
}

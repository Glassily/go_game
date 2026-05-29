#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::NativeOptions;
use eframe::egui::{Context, FontData, FontDefinitions};

mod gui;

fn main() {
    let mut options = NativeOptions::default();
    options.viewport = egui::viewport::ViewportBuilder::default().with_inner_size(egui::Vec2::new(1200.0, 800.0));
    let _ = eframe::run_native(
        "Go Game - SGF Editor",
        options,
        Box::new(|cc| {
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(gui::GoGui::new()))
        }),
    );
}

fn setup_custom_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    if let Ok(font_path) = std::env::var("SYSTEM_FONT_PATH") {
        if let Ok(font_data) = std::fs::read(&font_path) {
            fonts.font_data.insert(
                "system_font".to_owned(),
                FontData::from_static(Box::leak(font_data.into_boxed_slice())).into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system_font".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "system_font".to_owned());
        }
    } else {
        let possible_paths = if cfg!(windows) {
            vec![
                "C:\\Windows\\Fonts\\msyh.ttc",
                "C:\\Windows\\Fonts\\simsun.ttc",
                "C:\\Windows\\Fonts\\simhei.ttf",
                "C:\\Windows\\Fonts\\YaHei.ttf",
                "C:\\Windows\\Fonts\\msyhbd.ttc",
            ]
        } else if cfg!(target_os = "macos") {
            vec![
                "/System/Library/Fonts/PingFang.ttc",
                "/Library/Fonts/Arial Unicode.ttf",
            ]
        } else {
            vec!["/usr/share/fonts/truetype/wqy/wqy-microhei.ttc"]
        };

        for path in possible_paths {
            if let Ok(font_data) = std::fs::read(path) {
                fonts.font_data.insert(
                    "system_font".to_owned(),
                    FontData::from_static(Box::leak(font_data.into_boxed_slice())).into(),
                );
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "system_font".to_owned());
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .insert(0, "system_font".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

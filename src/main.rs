//! # Go Game - SGF 编辑器
//!
//! 基于 [egui](https://github.com/emilk/egui) 的围棋棋谱编辑器。
//!
//! # 功能特性
//! - **SGF 文件读写**：支持加载和保存围棋棋谱文件
//! - **棋盘操作**：落子、吃子、劫规则自动处理
//! - **编辑模式**：开启/关闭编辑，控制是否允许修改棋谱
//! - **让子棋**：支持 2-9 子让子棋设置
//! - **摆子模式**：自由放置棋子，不受规则限制
//! - **标记系统**：圆、三角、方框、叉号、字母标签
//! - **游戏树导航**：查看和管理变体分支
//! - **评论系统**：为节点添加和编辑注释
//!
//! # 快捷键
//! - `Ctrl+Z`：撤销
//! - `Ctrl+Shift+Z`：重做
//! - `←/→`：沿主变体前进/后退
//! - `Home/End`：跳转到开始/结束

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

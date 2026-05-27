use eframe::egui;
use egui::{Color32, Stroke, Vec2};

const BUTTON_HEIGHT: f32 = 36.0;

// Windows-like accent color (typical Windows 10/11 blue)
const WIN_BLUE: Color32 = Color32::from_rgb(0, 120, 215);
const WIN_TEXT: Color32 = Color32::from_rgb(32, 32, 32);

pub(crate) fn dialog_window(title: &str) -> egui::Window<'static> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .default_width(520.0)
        .movable(true)
}

pub(crate) fn styled_button(ui: &mut egui::Ui, text: &str, is_primary: bool) -> egui::Response {
    if is_primary {
        let btn = egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong())
            .min_size(Vec2::new(92.0, BUTTON_HEIGHT))
            .corner_radius(10.0)
            .fill(WIN_BLUE);
        ui.add(btn)
    } else {
        let btn = egui::Button::new(egui::RichText::new(text).color(WIN_TEXT))
            .min_size(Vec2::new(92.0, BUTTON_HEIGHT))
            .corner_radius(10.0)
            .stroke(Stroke::new(1.0, Color32::from_gray(200)));
        ui.add(btn)
    }
}

pub(crate) fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .strong()
            .size(14.0)
            .color(WIN_TEXT),
    );
}

pub(crate) fn dialog_separator(ui: &mut egui::Ui) {
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
}

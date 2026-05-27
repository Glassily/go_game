use eframe::egui;
use egui::{Color32, Vec2};

const BUTTON_HEIGHT: f32 = 32.0;

pub(crate) fn dialog_window(title: &str) -> egui::Window<'static> {
    egui::Window::new(title)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
}

pub(crate) fn styled_button(ui: &mut egui::Ui, text: &str, is_primary: bool) -> egui::Response {
    let button = egui::Button::new(text)
        .min_size(Vec2::new(80.0, BUTTON_HEIGHT))
        .corner_radius(8.0);
    if is_primary {
        ui.add(button.fill(Color32::from_rgb(66, 133, 244)))
    } else {
        ui.add(button)
    }
}

pub(crate) fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong().size(14.0));
}

pub(crate) fn dialog_separator(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

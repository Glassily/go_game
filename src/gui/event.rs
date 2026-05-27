use egui::InputState;
use egui::Key;

use super::GoGui;
use go_game::model::Move;

pub(super) fn handle_input(gui: &mut GoGui, input: &InputState) {
    // 键盘快捷键处理
    if input.key_pressed(Key::ArrowLeft) {
        gui.record.prev();
        gui.scroll_to_node = gui.record.current_index();
        gui.sync_comment_edit();
    }
    if input.key_pressed(Key::ArrowRight) {
        gui.record.next();
        gui.scroll_to_node = gui.record.current_index();
        gui.sync_comment_edit();
    }
    if input.key_pressed(Key::Home) {
        gui.record.first();
        gui.scroll_to_node = gui.record.current_index();
        gui.sync_comment_edit();
    }
    if input.key_pressed(Key::End) {
        gui.record.last();
        gui.scroll_to_node = gui.record.current_index();
        gui.sync_comment_edit();
    }
    // Ctrl+Z 撤销，Ctrl+Shift+Z 重做
    if input.modifiers.ctrl && input.key_pressed(Key::Z) && gui.edit_mode {
        if input.modifiers.shift {
            gui.record.redo();
        } else {
            gui.record.undo();
        }
        gui.scroll_to_node = gui.record.current_index();
        gui.sync_comment_edit();
    }

    // 鼠标滚轮沿主线下前进/后退（滚轮每格走一步，每格约36度）
    // 只在鼠标位于棋盘区域内时响应滚轮，且对话框未弹出
    if !gui.board_disabled {
        if let Some(hover_pos) = input.pointer.hover_pos() {
            if gui.board_rect.contains(hover_pos) {
                gui.scroll_accumulator += input.smooth_scroll_delta.y;
                if gui.scroll_accumulator >= 36.0 {
                    gui.record.next();
                    gui.scroll_to_node = gui.record.current_index();
                    gui.scroll_accumulator = 0.0;
                    gui.sync_comment_edit();
                } else if gui.scroll_accumulator <= -36.0 {
                    gui.record.prev();
                    gui.scroll_to_node = gui.record.current_index();
                    gui.scroll_accumulator = 0.0;
                    gui.sync_comment_edit();
                }
            }
        }
    }

    // 其他可能的全局输入处理可以在这里扩展
}

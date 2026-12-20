use egui::{Context, Key, Modifiers};

use super::GoGui;
use super::files::PendingFileAction;

pub(super) fn handle_input(gui: &mut GoGui, ctx: &Context) {
    let modal_open = gui.show_unsaved_dialog
        || gui.show_new_game_dialog
        || gui.show_tree_selector
        || gui.show_delete_confirm
        || gui.show_error_window
        || gui.show_illegal_move_popup
        || gui.show_info_window;
    let typed_in_text = ctx.text_edit_focused();

    if !modal_open {
        let mut file_command = None;
        ctx.input_mut(|input| {
            if input.consume_shortcut(&egui::KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::S,
            )) {
                file_command = Some("save_as");
            } else if input
                .consume_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::S))
            {
                file_command = Some("save");
            } else if !typed_in_text
                && input.consume_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::O))
            {
                file_command = Some("open");
            } else if !typed_in_text
                && input.consume_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::N))
            {
                file_command = Some("new");
            }
        });
        match file_command {
            Some("save_as") => {
                gui.save_document_as();
            }
            Some("save") => {
                gui.save_document(ctx);
            }
            Some("open") => gui.request_file_action(ctx, PendingFileAction::Open),
            Some("new") => gui.request_file_action(ctx, PendingFileAction::New),
            _ => {}
        }
    }

    if !typed_in_text && !modal_open {
        let mut edit_command = None;
        ctx.input_mut(|input| {
            if input.consume_shortcut(&egui::KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::Z,
            )) {
                edit_command = Some("redo");
            } else if input
                .consume_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::Z))
            {
                edit_command = Some("undo");
            } else if !input.modifiers.command
                && !input.modifiers.alt
                && input.consume_key(Modifiers::NONE, Key::P)
            {
                edit_command = Some("pass");
            }
        });
        match edit_command {
            Some("redo") if gui.edit_mode => {
                gui.commit_comment_edit();
                gui.record.redo();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }
            Some("undo") if gui.edit_mode => {
                gui.commit_comment_edit();
                gui.record.undo();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }
            Some("pass") if gui.edit_mode => gui.add_pass_move(),
            _ => {}
        }
    }

    let in_special_mode = gui.marking_mode || gui.placing_mode;
    if !typed_in_text && !modal_open && !in_special_mode {
        let mut navigate = None;
        ctx.input(|input| {
            if input.modifiers.ctrl || input.modifiers.command || input.modifiers.alt {
                return;
            }
            if input.key_pressed(Key::ArrowLeft) {
                navigate = Some(Key::ArrowLeft);
            } else if input.key_pressed(Key::ArrowRight) {
                navigate = Some(Key::ArrowRight);
            } else if input.key_pressed(Key::Home) {
                navigate = Some(Key::Home);
            } else if input.key_pressed(Key::End) {
                navigate = Some(Key::End);
            }
        });
        if let Some(key) = navigate {
            ctx.input_mut(|input| {
                let _ = input.consume_key(Modifiers::NONE, key);
            });
            match key {
                Key::ArrowLeft => {
                    gui.commit_comment_edit();
                    gui.record.prev();
                }
                Key::ArrowRight => {
                    gui.commit_comment_edit();
                    gui.record.next();
                }
                Key::Home => {
                    gui.commit_comment_edit();
                    gui.record.first();
                }
                Key::End => {
                    gui.commit_comment_edit();
                    gui.record.last();
                }
                _ => {}
            }
            gui.scroll_to_node = gui.record.current_index();
            gui.sync_comment_edit();
        }
    }

    // 鼠标滚轮沿主线前进/后退：只由棋盘区域接手，其他区域保留原生滚动。
    if !gui.board_disabled
        && !modal_open
        && !typed_in_text
        && !in_special_mode
        && !ctx.egui_is_using_pointer()
    {
        let (inside, delta) = ctx.input_mut(|input| {
            let inside = input
                .pointer
                .hover_pos()
                .is_some_and(|pos| gui.board_rect.contains(pos));
            if inside && input.smooth_scroll_delta.y != 0.0 {
                let delta = input.smooth_scroll_delta.y;
                input.smooth_scroll_delta.y = 0.0;
                (true, delta)
            } else {
                (inside, 0.0)
            }
        });
        if inside {
            gui.scroll_accumulator += delta;
            if gui.scroll_accumulator >= 36.0 {
                gui.commit_comment_edit();
                gui.record.next();
                gui.scroll_to_node = gui.record.current_index();
                gui.scroll_accumulator = 0.0;
                gui.sync_comment_edit();
            } else if gui.scroll_accumulator <= -36.0 {
                gui.commit_comment_edit();
                gui.record.prev();
                gui.scroll_to_node = gui.record.current_index();
                gui.scroll_accumulator = 0.0;
                gui.sync_comment_edit();
            }
        } else {
            gui.scroll_accumulator = 0.0;
        }
    } else {
        gui.scroll_accumulator = 0.0;
    }
}

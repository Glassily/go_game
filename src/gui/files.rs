//! 桌面文件操作、未保存保护和窗口标题。

use std::path::{Path, PathBuf};

use eframe::egui::{self, ViewportCommand};

use super::GoGui;
use super::helpers::styled_button;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PendingFileAction {
    New,
    Open,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveOutcome {
    Saved,
    Cancelled,
    Failed,
}

impl GoGui {
    /// 把评论输入框里尚未点击 Save 的内容提交到当前节点。
    pub(super) fn commit_comment_edit(&mut self) {
        if !self.edit_mode {
            return;
        }
        let Some(idx) = self.record.current_index() else {
            return;
        };
        let committed = self.record.get_comment(idx).unwrap_or_default();
        if self.comment_edit != committed {
            self.record.set_comment(idx, self.comment_edit.clone());
        }
    }

    /// 从当前树刷新 Game Info 编辑框，打开文件和点击 Game Info 共用。
    pub(super) fn load_info_fields_from_record(&mut self) {
        let info = self.record.get_game_info();
        self.info_game_name = info.game_name.unwrap_or_default();
        self.info_black = info.black.unwrap_or_default();
        self.info_black_rank = info.black_rank.unwrap_or_default();
        self.info_white = info.white.unwrap_or_default();
        self.info_white_rank = info.white_rank.unwrap_or_default();
        self.info_event = info.event.unwrap_or_default();
        self.info_round = info.round.unwrap_or_default();
        self.info_place = info.place.unwrap_or_default();
        self.info_date = info.date.unwrap_or_default();
        self.info_komi = info.komi.unwrap_or_default();
        self.info_result = info.result.unwrap_or_default();
        self.info_rules = info.rules.unwrap_or_default();
        self.info_handicap = info.handicap.unwrap_or_default();
        self.info_black_team = info.black_team.unwrap_or_default();
        self.info_white_team = info.white_team.unwrap_or_default();
        self.info_user = info.user.unwrap_or_default();
    }

    fn show_error(&mut self, message: String) {
        self.error_message = message;
        self.show_error_window = true;
    }

    fn document_display_name(&self) -> String {
        self.current_file_path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.sgf".to_string())
    }

    /// 有未保存修改时更新标题栏，让用户始终知道当前文档状态。
    pub(super) fn update_window_title(&mut self, ctx: &egui::Context) {
        let title = format!(
            "Go Game - SGF Editor — {}{}",
            self.document_display_name(),
            if self.record.is_modified() { " *" } else { "" }
        );
        if title != self.last_window_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_window_title = title;
        }
    }

    /// 用户提出打开、新建或退出：有改动时先询问，没有改动直接执行。
    pub(super) fn request_file_action(&mut self, ctx: &egui::Context, action: PendingFileAction) {
        self.commit_comment_edit();
        if self.record.is_modified() {
            self.pending_file_action = Some(action);
            self.show_unsaved_dialog = true;
            self.board_disabled = true;
        } else {
            self.perform_file_action(ctx, action);
        }
    }

    fn perform_file_action(&mut self, ctx: &egui::Context, action: PendingFileAction) {
        self.show_unsaved_dialog = false;
        self.pending_file_action = None;
        match action {
            PendingFileAction::New => {
                self.new_game_from_tree_selector = false;
                self.show_new_game_dialog = true;
            }
            PendingFileAction::Open => self.open_sgf(ctx),
            PendingFileAction::Quit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn open_sgf(&mut self, _ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SGF files", &["sgf"])
            .pick_file()
        else {
            return;
        };
        match self.record.load_from_file(&path) {
            Ok(()) => {
                self.current_file_path = Some(path);
                self.marking_mode = false;
                self.placing_mode = false;
                self.move_order_offset = 0;
                self.sync_comment_edit();
                self.load_info_fields_from_record();
                let info = self.record.get_game_info();
                if let Some(rules) = info.rules {
                    self.new_game_rules = rules;
                }
                if let Some(komi) = info.komi {
                    self.new_game_komi = komi;
                }
            }
            Err(error) => {
                let message = match error {
                    go_game::GoError::Io(error) => format!("Failed to read file: {}", error),
                    go_game::GoError::Parse(error) => format!("SGF parse error: {}", error),
                    error => format!("Failed to load file: {}", error),
                };
                self.show_error(message);
            }
        }
    }

    fn with_sgf_extension(mut path: PathBuf) -> PathBuf {
        if path.extension().is_none() {
            path.set_extension("sgf");
        }
        path
    }

    fn write_document(&mut self, path: &Path) -> SaveOutcome {
        match self.record.save_to_file(path) {
            Ok(()) => {
                self.current_file_path = Some(path.to_path_buf());
                self.record.mark_saved();
                SaveOutcome::Saved
            }
            Err(error) => {
                self.show_error(format!("Failed to save file: {}", error));
                SaveOutcome::Failed
            }
        }
    }

    /// 保存当前文档；没有路径时打开另存为对话框。
    pub(super) fn save_document(&mut self, _ctx: &egui::Context) -> SaveOutcome {
        self.commit_comment_edit();
        if let Some(path) = self.current_file_path.clone() {
            self.write_document(&path)
        } else {
            self.save_document_as()
        }
    }

    pub(super) fn save_document_as(&mut self) -> SaveOutcome {
        self.commit_comment_edit();
        let default_name = self
            .current_file_path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.sgf".to_string());
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SGF files", &["sgf"])
            .set_file_name(default_name)
            .save_file()
        else {
            return SaveOutcome::Cancelled;
        };
        let path = Self::with_sgf_extension(path);
        self.write_document(&path)
    }

    /// 关闭窗口由 eframe 收到 CloseRequested 后调用；未保存改动先取消关闭。
    pub(super) fn handle_close_request(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested()) && !self.allow_close {
            self.commit_comment_edit();
            if self.record.is_modified() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.pending_file_action = Some(PendingFileAction::Quit);
                self.show_unsaved_dialog = true;
            } else {
                // 没有未保存修改，不拦截本次关闭请求。
                self.allow_close = true;
            }
        }
    }

    /// 未保存修改对话框：保存、放弃或取消。
    pub(super) fn unsaved_changes_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_unsaved_dialog {
            return;
        }
        self.board_disabled = true;
        let action = self.pending_file_action.unwrap_or(PendingFileAction::Quit);
        let action_text = match action {
            PendingFileAction::New => "create a new game",
            PendingFileAction::Open => "open another SGF file",
            PendingFileAction::Quit => "quit",
        };
        let mut choice = None;
        let style = ctx.global_style().as_ref().clone();
        egui::Modal::new(egui::Id::new("unsaved_changes_modal"))
            .frame(egui::Frame::window(&style))
            .show(ctx, |ui| {
                ui.set_width(430.0);
                ui.add_space(super::SPACING);
                ui.heading("Unsaved Changes");
                ui.add_space(super::SPACING);
                ui.label(format!(
                    "You have unsaved changes in {}.",
                    self.document_display_name()
                ));
                ui.label(format!(
                    "Do you want to save them before you {}?",
                    action_text
                ));
                ui.add_space(super::SECTION_SPACING);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if styled_button(ui, "Save", true).clicked() {
                            choice = Some("save");
                        }
                        if styled_button(ui, "Discard", false).clicked() {
                            choice = Some("discard");
                        }
                        if styled_button(ui, "Cancel", false).clicked() {
                            choice = Some("cancel");
                        }
                    });
                });
                ui.add_space(super::SPACING);
            });
        if choice.is_none() && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            choice = Some("cancel");
        }

        match choice {
            Some("cancel") => {
                self.show_unsaved_dialog = false;
                self.pending_file_action = None;
            }
            Some("discard") => {
                self.show_unsaved_dialog = false;
                self.perform_file_action(ctx, action);
            }
            Some("save") => match self.save_document(ctx) {
                SaveOutcome::Saved => {
                    self.show_unsaved_dialog = false;
                    self.perform_file_action(ctx, action);
                }
                SaveOutcome::Cancelled => {
                    // 用户取消路径选择，继续保留未保存确认对话框。
                }
                SaveOutcome::Failed => {
                    self.show_unsaved_dialog = false;
                    self.pending_file_action = None;
                }
            },
            _ => {}
        }
    }
}

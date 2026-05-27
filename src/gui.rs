//! # GUI - 围棋编辑器界面
//!
//! 基于 egui 的围棋棋谱编辑界面。
//!
//! # 界面布局
//! - **顶部菜单栏**：文件、编辑、视图菜单
//! - **左侧工具栏**：导航按钮、编辑模式开关
//! - **中央棋盘**：可交互的围棋棋盘
//! - **右侧面板**：评论面板（可选）、游戏树面板（可选）
//!
//! # 操作模式
//! 1. **普通模式**：正常落子，受围棋规则约束
//! 2. **标记模式**：点击添加视觉标记（圆、三角等）
//! 3. **摆子模式**：自由放置棋子，不受规则限制
//!
//! # 编辑控制
//! - 关闭编辑模式后，所有修改操作将被禁止
//! - 标记模式优先级最高，优先于摆子模式和普通模式

use eframe::egui;
use egui::{Color32, Layout, Sense, Stroke, Vec2};
use std::collections::HashMap;

use go_game::Board;
use go_game::GoError;
use go_game::model::{Color, Move, Point};
use go_game::record::{GoRecord, NodeInfo, StoneMark, default_komi};

const BUTTON_HEIGHT: f32 = 32.0;
const SPACING: f32 = 12.0;
const SECTION_SPACING: f32 = 16.0;

fn dialog_window(title: &str) -> egui::Window<'static> {
    egui::Window::new(title)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
}

fn styled_button(ui: &mut egui::Ui, text: &str, is_primary: bool) -> egui::Response {
    let button = egui::Button::new(text)
        .min_size(Vec2::new(80.0, BUTTON_HEIGHT))
        .corner_radius(8.0);
    if is_primary {
        ui.add(button.fill(Color32::from_rgb(66, 133, 244)))
    } else {
        ui.add(button)
    }
}

fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong().size(14.0));
}

fn dialog_separator(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

/// 围棋 SGF 编辑器的主结构体
///
/// 负责管理棋局记录、界面状态和各种交互逻辑
pub struct GoGui {
    /// 棋局记录，包含树形结构和棋盘状态
    record: GoRecord,
    /// 是否处于编辑模式（允许落子）
    edit_mode: bool,
    /// 是否显示游戏树面板
    show_tree: bool,
    /// 是否显示坐标（A-T, 1-19）
    show_coords: bool,
    /// 是否使用深色主题
    dark_theme: bool,
    /// 是否显示下一步提示（半透明棋子）
    show_next_moves: bool,
    /// 是否显示棋子手数
    show_move_numbers: bool,
    /// 评论编辑框的内容
    comment_edit: String,
    /// 是否显示评论面板
    show_comment_panel: bool,
    /// 右键菜单选中的节点索引
    context_node: Option<usize>,
    /// 右键点击的棋盘坐标
    context_point: Option<Point>,
    /// 右键菜单位置
    context_pos: egui::Pos2,
    /// 是否显示右键菜单窗口
    show_context_window: bool,
    /// 树面板右键菜单选中的节点索引
    tree_context_node: Option<usize>,
    /// 树面板右键菜单位置
    tree_context_pos: egui::Pos2,
    /// 是否显示树面板右键菜单
    show_tree_context_menu: bool,
    /// 删除确认对话框选中的节点索引
    confirm_delete_node: Option<usize>,
    /// 是否显示删除确认对话框
    show_delete_confirm: bool,
    /// 游戏名称
    info_game_name: String,
    /// 黑方棋手姓名
    info_black: String,
    /// 黑方段位/等级
    info_black_rank: String,
    /// 白方棋手姓名
    info_white: String,
    /// 白方段位/等级
    info_white_rank: String,
    /// 比赛名称
    info_event: String,
    /// 轮次
    info_round: String,
    /// 比赛地点
    info_place: String,
    /// 比赛日期
    info_date: String,
    /// 贴目值
    info_komi: String,
    /// 比赛结果
    info_result: String,
    /// 规则体系
    info_rules: String,
    /// 让子数
    info_handicap: String,
    /// 黑方队伍
    info_black_team: String,
    /// 白方队伍
    info_white_team: String,
    /// 用户名
    info_user: String,
    /// 是否显示游戏信息窗口
    show_info_window: bool,
    /// 是否显示错误窗口
    show_error_window: bool,
    /// 错误信息内容
    error_message: String,
    /// 是否显示非法落子弹窗
    show_illegal_move_popup: bool,
    /// 非法落子错误信息
    illegal_move_error: Option<String>,
    /// 是否显示新建游戏对话框
    show_new_game_dialog: bool,
    /// 新游戏的棋盘大小
    new_game_board_size: u8,
    /// 新游戏的规则
    new_game_rules: String,
    /// 新游戏的贴目值
    new_game_komi: String,
    /// 用户是否手动编辑过贴目值
    new_game_komi_edited: bool,
    /// 新游戏的让子数
    new_game_handicap: u8,
    /// 新建游戏对话框是否从树选择对话框打开（用于添加新树）
    new_game_from_tree_selector: bool,
    /// 滚动计数器（用于滚轮每格走一步，每格约36度）
    scroll_accumulator: f32,
    /// 棋盘区域矩形（用于判断鼠标是否在棋盘内）
    board_rect: egui::Rect,
    /// 需要滚动到的高亮节点索引（用于前进/后退后自动滚动）
    scroll_to_node: Option<usize>,
    /// 当前文件路径（用于 Save 操作）
    current_file_path: Option<std::path::PathBuf>,
    /// 是否处于标记模式
    marking_mode: bool,
    /// 当前选择的标记类型
    current_mark: StoneMark,
    /// 是否显示标记选择面板
    show_mark_panel: bool,
    /// 落子次序偏移（0=正常，1=白先行）
    move_order_offset: i8,
    /// 是否显示树选择对话框
    show_tree_selector: bool,
    /// 棋盘是否禁用（对话框弹出时禁用）
    board_disabled: bool,
    /// 是否处于摆子模式
    placing_mode: bool,
    /// 摆子的颜色
    placing_color: Color,
}

impl GoGui {
    /// 创建新的围棋 GUI 实例
    pub fn new() -> Self {
        Self {
            record: GoRecord::default(),
            edit_mode: true,
            show_tree: true,
            show_coords: true,
            dark_theme: false,
            show_next_moves: true,
            show_move_numbers: true,
            comment_edit: String::new(),
            show_comment_panel: true,
            context_node: None,
            context_point: None,
            context_pos: egui::pos2(0.0, 0.0),
            show_context_window: false,
            tree_context_node: None,
            tree_context_pos: egui::pos2(0.0, 0.0),
            show_tree_context_menu: false,
            confirm_delete_node: None,
            show_delete_confirm: false,
            info_game_name: String::new(),
            info_black: String::new(),
            info_black_rank: String::new(),
            info_white: String::new(),
            info_white_rank: String::new(),
            info_event: String::new(),
            info_round: String::new(),
            info_place: String::new(),
            info_date: String::new(),
            info_komi: String::from("6.5"),
            info_result: String::new(),
            info_rules: String::new(),
            info_handicap: String::new(),
            info_black_team: String::new(),
            info_white_team: String::new(),
            info_user: String::new(),
            show_info_window: false,
            show_error_window: false,
            error_message: String::new(),
            show_illegal_move_popup: false,
            illegal_move_error: None,
            show_new_game_dialog: false,
            new_game_board_size: 19,
            new_game_rules: String::from("Japanese"),
            new_game_komi: String::from("6.5"),
            new_game_komi_edited: false,
            new_game_handicap: 0,
            new_game_from_tree_selector: false,
            scroll_accumulator: 0.0,
            board_rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(0.0, 0.0)),
            scroll_to_node: None,
            current_file_path: None,
            marking_mode: false,
            current_mark: StoneMark::Circle,
            show_mark_panel: false,
            move_order_offset: 0,
            placing_mode: false,
            placing_color: Color::Black,
            show_tree_selector: false,
            board_disabled: false,
        }
    }

    /// 在任何可能改变 current 的操作后同步评论编辑框
    /// 当跳转到某个节点时，更新评论编辑框以显示该节点的评论
    fn sync_comment_edit(&mut self) {
        if let Some(idx) = self.record.current_index() {
            self.comment_edit = self.record.get_comment(idx).unwrap_or_default();
        } else {
            self.comment_edit.clear();
        }
    }
}

impl eframe::App for GoGui {
    /// UI 主循环，处理输入和渲染
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // 只有当没有任何对话框打开时才重置棋盘禁用状态
        let any_dialog_open = self.show_context_window
            || self.show_tree_context_menu
            || self.show_delete_confirm
            || self.show_info_window
            || self.show_error_window
            || self.show_illegal_move_popup
            || self.show_new_game_dialog
            || self.show_tree_selector;
        if !any_dialog_open {
            self.board_disabled = false;
        }

        ui.input(|input| {
            // 键盘快捷键处理
            if input.key_pressed(egui::Key::ArrowLeft) {
                self.record.prev();
                self.scroll_to_node = self.record.current_index();
                self.sync_comment_edit();
            }
            if input.key_pressed(egui::Key::ArrowRight) {
                self.record.next();
                self.scroll_to_node = self.record.current_index();
                self.sync_comment_edit();
            }
            if input.key_pressed(egui::Key::Home) {
                self.record.first();
                self.scroll_to_node = self.record.current_index();
                self.sync_comment_edit();
            }
            if input.key_pressed(egui::Key::End) {
                self.record.last();
                self.scroll_to_node = self.record.current_index();
                self.sync_comment_edit();
            }
            // Ctrl+Z 撤销，Ctrl+Shift+Z 重做
            if input.modifiers.ctrl && input.key_pressed(egui::Key::Z) && self.edit_mode {
                if input.modifiers.shift {
                    self.record.redo();
                } else {
                    self.record.undo();
                }
                self.scroll_to_node = self.record.current_index();
                self.sync_comment_edit();
            }

            // 鼠标滚轮沿主线下前进/后退（滚轮每格走一步，每格约36度）
            // 只在鼠标位于棋盘区域内时响应滚轮，且对话框未弹出
            if !self.board_disabled {
                if let Some(hover_pos) = input.pointer.hover_pos() {
                    if self.board_rect.contains(hover_pos) {
                        self.scroll_accumulator += input.smooth_scroll_delta.y;
                        if self.scroll_accumulator >= 36.0 {
                            self.record.next();
                            self.scroll_to_node = self.record.current_index();
                            self.scroll_accumulator = 0.0;
                            self.sync_comment_edit();
                        } else if self.scroll_accumulator <= -36.0 {
                            self.record.prev();
                            self.scroll_to_node = self.record.current_index();
                            self.scroll_accumulator = 0.0;
                            self.sync_comment_edit();
                        }
                    }
                }
            }
        });
        // 渲染各个面板
        self.top_panel(ui);
        self.status_bar(ui);
        self.central_panel(ui);
        self.info_window(ui);
        self.error_window(ui);
        self.illegal_move_popup(ui);
        self.context_menu(ui);
        self.tree_context_menu(ui);
        self.delete_confirm_dialog(ui);
        self.new_game_dialog(ui);
        self.tree_selector_dialog(ui);
    }
}

impl GoGui {
    /// 顶部面板：包含菜单栏和导航按钮
    fn top_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_panel").show_inside(ui, |ui| {
            // 菜单栏
            egui::MenuBar::new().ui(ui, |ui| {
                self.file_menu(ui);
                self.edit_menu(ui);
                self.view_menu(ui);
                self.help_menu(ui);
            });

            // 导航按钮行
            ui.horizontal(|ui| {
                let tree_count = self.record.get_roots().len();
                let current_root_idx = self
                    .record
                    .get_current_root()
                    .and_then(|r| self.record.get_roots().iter().position(|&x| x == r))
                    .map(|i| i + 1)
                    .unwrap_or(1);
                let tree_label = if tree_count > 1 {
                    format!("Tree {}/{}", current_root_idx, tree_count)
                } else {
                    "Tree".to_string()
                };
                if ui.button(tree_label).clicked() {
                    self.show_tree_selector = true;
                }

                let in_special_mode = self.marking_mode || self.placing_mode;
                if ui.button("|<").clicked() && !in_special_mode {
                    self.record.first();
                    self.scroll_to_node = self.record.current_index();
                    self.sync_comment_edit();
                }
                if ui.button("<").clicked() && !in_special_mode {
                    self.record.prev();
                    self.scroll_to_node = self.record.current_index();
                    self.sync_comment_edit();
                }
                if ui.button(">").clicked() && !in_special_mode {
                    self.record.next();
                    self.scroll_to_node = self.record.current_index();
                    self.sync_comment_edit();
                }
                if ui.button(">|").clicked() && !in_special_mode {
                    self.record.last();
                    self.scroll_to_node = self.record.current_index();
                    self.sync_comment_edit();
                }

                if ui.selectable_label(false, "Swap").clicked() {
                    self.move_order_offset = 1 - self.move_order_offset;
                }

                ui.separator();

                if ui.selectable_label(self.placing_mode, "Place").clicked() {
                    self.placing_mode = !self.placing_mode;
                    if self.placing_mode {
                        self.placing_color = self.record.next_to_move();
                        if self.move_order_offset == 1 {
                            self.placing_color = self.placing_color.opposite();
                        }
                    }
                }

                if self.placing_mode {
                    ui.separator();
                    let color_text = if self.placing_color == Color::Black {
                        "Black"
                    } else {
                        "White"
                    };
                    if ui
                        .selectable_label(
                            self.placing_color == Color::Black,
                            format!("{} ■", color_text),
                        )
                        .clicked()
                    {
                        self.placing_color = self.placing_color.opposite();
                    }
                }

                ui.separator();

                if ui.selectable_label(self.marking_mode, "Mark").clicked() {
                    self.marking_mode = !self.marking_mode;
                    if self.marking_mode {
                        self.show_mark_panel = true;
                    }
                }

                if self.marking_mode {
                    ui.separator();
                    ui.label("Mark:");
                    let is_letter_mark =
                        matches!(self.current_mark, go_game::record::StoneMark::Letter(_));
                    if ui.selectable_label(is_letter_mark, "A").clicked() {
                        self.current_mark = go_game::record::StoneMark::Letter(0);
                    }

                    for (mark, label) in [
                        (go_game::record::StoneMark::Circle, "○"),
                        (go_game::record::StoneMark::Triangle, "△"),
                        (go_game::record::StoneMark::Square, "□"),
                        (go_game::record::StoneMark::XMark, "X"),
                    ]
                    .iter()
                    {
                        let is_selected = self.current_mark == *mark;
                        if ui.selectable_label(is_selected, *label).clicked() {
                            self.current_mark = *mark;
                        }
                    }

                    if ui.button("Clear").clicked() && self.edit_mode {
                        self.record.clear_marks();
                    }
                }
            });
        });
    }

    /// 文件菜单：新建、打开、保存、退出
    fn file_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("File", |ui| {
            // 新建游戏
            if ui.button("New").clicked() {
                self.show_new_game_dialog = true;
                self.current_file_path = None;
                ui.close();
            }
            // 打开 SGF 文件
            if ui.button("Open SGF").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("sgf file", &["sgf"])
                    .pick_file()
                {
                    match self.record.load_from_file(&path) {
                        Ok(()) => {
                            self.sync_comment_edit();
                            self.current_file_path = Some(path);
                            self.marking_mode = false;
                            self.placing_mode = false;
                            // 加载游戏信息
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
                            self.info_komi = info.komi.clone().unwrap_or_default();
                            self.info_result = info.result.unwrap_or_default();
                            self.info_rules = info.rules.clone().unwrap_or_default();
                            self.info_handicap = info.handicap.unwrap_or_default();
                            self.info_black_team = info.black_team.unwrap_or_default();
                            self.info_white_team = info.white_team.unwrap_or_default();
                            self.info_user = info.user.unwrap_or_default();
                            // 同步到新建对话框
                            if let Some(ref rules) = info.rules {
                                self.new_game_rules = rules.clone();
                            }
                            if let Some(ref komi) = info.komi {
                                self.new_game_komi = komi.clone();
                            }
                        }
                        Err(e) => {
                            self.show_error_window = true;
                            self.error_message = match e {
                                GoError::Io(err) => format!("Failed to read file: {}", err),
                                GoError::Parse(err) => format!("SGF parse error: {}", err),
                                _ => format!("Failed to load file: {}", e),
                            };
                        }
                    }
                }
                ui.close();
            }
            // 保存
            if ui.button("Save").clicked() {
                if let Some(ref path) = self.current_file_path {
                    if let Err(e) = self.record.save_to_file(path) {
                        self.show_error_window = true;
                        self.error_message = format!("Failed to save file: {}", e);
                    }
                } else {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("sgf file", &["sgf"])
                        .save_file()
                    {
                        if let Err(e) = self.record.save_to_file(&path) {
                            self.show_error_window = true;
                            self.error_message = format!("Failed to save file: {}", e);
                        } else {
                            self.current_file_path = Some(path);
                        }
                    }
                }
                ui.close();
            }
            // 另存为 SGF 文件
            if ui.button("Save As").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("sgf file", &["sgf"])
                    .save_file()
                {
                    if let Err(e) = self.record.save_to_file(&path) {
                        self.show_error_window = true;
                        self.error_message = format!("Failed to save file: {}", e);
                    } else {
                        self.current_file_path = Some(path);
                    }
                }
                ui.close();
            }
            // 退出程序
            if ui.button("Quit").clicked() {
                std::process::exit(0);
            }
        });
    }

    /// 编辑菜单：撤销、重做、切换编辑模式
    fn edit_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Edit", |ui| {
            if ui.button("Undo (Ctrl+Z)").clicked() && self.edit_mode {
                self.record.undo();
                ui.close();
            }
            if ui.button("Redo (Ctrl+Shift+Z)").clicked() && self.edit_mode {
                self.record.redo();
                ui.close();
            }
            if ui
                .button(format!(
                    "Toggle Edit Mode ({})",
                    if self.edit_mode { "ON" } else { "OFF" }
                ))
                .clicked()
            {
                self.edit_mode = !self.edit_mode;
                ui.close();
            }
        });
    }

    /// 视图菜单：主题、游戏树、坐标、评论面板、下一步提示、手数显示
    fn view_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("View", |ui| {
            if ui.checkbox(&mut self.dark_theme, "Dark theme").clicked() {
                if self.dark_theme {
                    ui.ctx().set_visuals(egui::Visuals::dark());
                } else {
                    ui.ctx().set_visuals(egui::Visuals::light());
                }
            }
            ui.checkbox(&mut self.show_tree, "Show game tree");
            ui.checkbox(&mut self.show_coords, "Show coordinates");
            ui.checkbox(&mut self.show_comment_panel, "Show comment panel");
            ui.checkbox(&mut self.show_next_moves, "Show next moves");
            ui.checkbox(&mut self.show_move_numbers, "Show move numbers");
        });
    }

    /// 帮助菜单
    fn help_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Help", |ui| {
            ui.label("Go SGF Editor");
        });
    }

    /// 中央面板：包含棋盘和可选的游戏树
    fn central_panel(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let avail = ui.available_rect_before_wrap();

            if self.show_tree {
                // 计算树面板宽度：基于窗口宽度的基础宽度乘以系数，使其随窗口大小变化
                let win_w = avail.width();
                let base_panel_w = (win_w * 0.28).clamp(200.0, 420.0);
                let coef = (win_w / 1200.0).clamp(0.6, 1.2);
                let tree_w = (base_panel_w * coef).min(win_w * 0.6);

                let gap = 8.0;

                let board_area_w = (avail.width() - tree_w - gap).max(120.0);

                // 绝对矩形分配：将棋盘放左，树面板放在中央面板的最右侧（靠右布局）
                let left_rect =
                    egui::Rect::from_min_size(avail.min, Vec2::new(board_area_w, avail.height()));
                let tree_rect = egui::Rect::from_min_max(
                    egui::pos2(avail.right() - tree_w, avail.top()),
                    egui::pos2(avail.right(), avail.bottom()),
                );

                // --- 棋盘区域 ---
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .sense(Sense::click())
                        .max_rect(left_rect),
                    |ui| {
                        // 棋盘绘制
                        let avail_child = ui.available_rect_before_wrap();
                        let board_size = avail_child.width().min(avail_child.height());
                        let center = avail_child.center();
                        let min_pos = center - Vec2::splat(board_size * 0.5);
                        let board_rect =
                            egui::Rect::from_min_size(min_pos, Vec2::splat(board_size));

                        let response = ui.allocate_rect(board_rect, egui::Sense::click());
                        let board_rect = response.rect;

                        let next_moves = if self.show_next_moves {
                            self.record.get_variation_moves()
                        } else {
                            vec![]
                        };
                        let last_move = self.record.get_current_move_info().map(|(c, p, _)| (p, c));
                        let moves_to_show = if self.show_move_numbers {
                            self.record.get_moves_to_current()
                        } else {
                            vec![]
                        };
                        draw_board(
                            ui,
                            board_rect,
                            &self.record.board,
                            self.show_coords,
                            &next_moves,
                            last_move,
                            self.show_move_numbers,
                            &moves_to_show,
                            &self.record.get_marks(),
                        );

                        // 左键点击处理
                        if response.clicked() && !self.show_context_window && !self.board_disabled {
                            if let Some(pos) = response.interact_pointer_pos() {
                                if let Some(pt) =
                                    screen_pos_to_point(board_rect, pos, self.record.board_size())
                                {
                                    if !self.edit_mode {
                                        return;
                                    }

                                    if self.marking_mode {
                                        // 标记模式：切换标记（优先级最高）
                                        let marks = self.record.get_marks();
                                        if let Some(existing) = marks.get(&pt) {
                                            if *existing == self.current_mark {
                                                self.record.remove_mark(pt);
                                            } else {
                                                self.record.set_mark(pt, self.current_mark);
                                            }
                                        } else {
                                            self.record.set_mark(pt, self.current_mark);
                                        }
                                    } else if self.placing_mode {
                                        // 摆子模式：自由放置或移除棋子
                                        let stones = self.record.get_stones();
                                        if let Some(existing_color) = stones.get(&pt) {
                                            if *existing_color == self.placing_color {
                                                self.record.remove_stone(pt);
                                            } else {
                                                self.record.place_stone(pt, self.placing_color);
                                            }
                                        } else {
                                            self.record.place_stone(pt, self.placing_color);
                                        }
                                    } else {
                                        // 普通模式：落子
                                        let mut next_color = self.record.next_to_move();
                                        if self.move_order_offset == 1 {
                                            next_color = next_color.opposite();
                                        }
                                        let mv = Move::new(next_color, pt);
                                        if let Err(e) = self.record.add_move(mv) {
                                            self.show_illegal_move_popup = true;
                                            self.illegal_move_error = Some(format!("{:?}", e));
                                        }
                                    }
                                }
                            }
                        }

                        // 右键点击显示上下文菜单
                        if response.secondary_clicked()
                            && !self.show_context_window
                            && !self.board_disabled
                        {
                            if let Some(pos) = response.interact_pointer_pos() {
                                if let Some(pt) =
                                    screen_pos_to_point(board_rect, pos, self.record.board_size())
                                {
                                    self.context_node = self.record.find_move_at_point(pt);
                                    self.context_point = Some(pt);
                                    self.context_pos = pos;
                                    self.show_context_window = true;
                                }
                            }
                        }

                        // 更新棋盘区域矩形，供滚轮事件判断
                        self.board_rect = board_rect;
                    },
                );

                // --- 游戏树面板 ---
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .layout(Layout::top_down(egui::Align::LEFT))
                        .sense(Sense::click())
                        .max_rect(tree_rect),
                    |ui| {
                        // // 评论面板
                        if self.show_comment_panel {
                            ui.label("Comment");
                            ui.add(
                                egui::TextEdit::multiline(&mut self.comment_edit).desired_rows(4),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Save").clicked() && self.edit_mode {
                                    if let Some(i) = self.record.current_index() {
                                        self.record.set_comment(i, self.comment_edit.clone());
                                    }
                                }
                                if ui.button("Clear").clicked() {
                                    self.comment_edit.clear();
                                }
                            });
                            ui.separator();
                        }

                        ui.label("Game Tree");

                        // tree_panel绘制
                        let node_views: Vec<(usize, NodeInfo)> = self.record.all_nodes();
                        let max_depth = node_views.iter().map(|t| t.1.depth).max().unwrap_or(0);

                        // 列分配算法：为每个节点分配列号，确保同列的节点不会重叠
                        let mut col_map: HashMap<usize, usize> = HashMap::new();
                        let mut next_col: usize = 1;
                        fn assign_cols(
                            tree: &go_game::sgf::GameTree,
                            idx: usize,
                            col_map: &mut HashMap<usize, usize>,
                            next_col: &mut usize,
                            parent_col: usize,
                        ) {
                            if col_map.contains_key(&idx) {
                                return;
                            }
                            col_map.insert(idx, parent_col);
                            let children = tree.get_children(idx).to_vec();
                            if children.is_empty() {
                                return;
                            }
                            // 第一个子节点继承父节点的列
                            let mut iter = children.into_iter();
                            if let Some(first) = iter.next() {
                                assign_cols(tree, first, col_map, next_col, parent_col);
                            }
                            // 后续子节点使用新列
                            for c in iter {
                                let this_col = *next_col;
                                *next_col += 1;
                                assign_cols(tree, c, col_map, next_col, this_col);
                            }
                        }
                        if let Some(root) = self.record.get_current_root() {
                            assign_cols(&self.record.tree, root, &mut col_map, &mut next_col, 0);
                        }

                        let max_col = col_map.values().copied().max().unwrap_or(0);

                        // 布局参数（更紧凑以适应子面板）
                        let row_h = 36.0;
                        let col_w = 40.0;
                        let dot_size = 16.0;
                        let canvas_w = (max_col as f32 + 1.0) * col_w + 20.0;
                        let canvas_h = (max_depth as f32 + 2.0) * row_h + 20.0;

                        let scroll_to_node = self.scroll_to_node;
                        self.scroll_to_node = None;

                        egui::ScrollArea::both().show_viewport(ui, |ui, _viewport| {
                            // 限制最小宽度为 canvas_w，但不会超出子面板宽度
                            ui.set_min_width(canvas_w.min(tree_w - 8.0));
                            //ui.set_max_height(self.board_rect.height()*0.5);
                            ui.allocate_space(Vec2::new(canvas_w, canvas_h));
                            let origin = ui.min_rect().min;
                            let painter = ui.painter();

                            // 收集所有节点的位置信息
                            let mut nodes_sorted = node_views.clone();
                            nodes_sorted.sort_by(|a, b| {
                                a.1.depth.cmp(&b.1.depth).then_with(|| {
                                    let ca = col_map.get(&a.0).copied().unwrap_or(0);
                                    let cb = col_map.get(&b.0).copied().unwrap_or(0);
                                    ca.cmp(&cb)
                                })
                            });
                            let mut pos_map: HashMap<usize, egui::Pos2> = HashMap::new();
                            let mut rect_map: HashMap<usize, egui::Rect> = HashMap::new();
                            for (idx, info) in &nodes_sorted {
                                let col = col_map.get(idx).copied().unwrap_or(0) as f32;
                                let x = origin.x + 12.0 + col * col_w;
                                let y = origin.y + 8.0 + info.depth as f32 * row_h;
                                let node_rect = egui::Rect::from_min_size(
                                    egui::pos2(x, y),
                                    Vec2::new(dot_size + 8.0, dot_size + 8.0),
                                );
                                pos_map.insert(*idx, node_rect.center());
                                rect_map.insert(*idx, node_rect);
                            }

                            // 自动滚动到目标节点
                            if let Some(target_idx) = scroll_to_node {
                                if let Some(target_rect) = rect_map.get(&target_idx) {
                                    ui.scroll_to_rect(*target_rect, Some(egui::Align::Center));
                                }
                            }

                            // 绘制连线（使用折线连接父子节点）
                            for (idx, _info) in &nodes_sorted {
                                if let Some(parent) = self.record.tree.get_parent(*idx) {
                                    if let (Some(&a), Some(&b)) =
                                        (pos_map.get(&parent), pos_map.get(idx))
                                    {
                                        // 三段式折线：水平->垂直->水平
                                        let mid_y = (a.y + b.y) * 0.5;
                                        let p1 = egui::Pos2::new(a.x, mid_y);
                                        let p2 = egui::Pos2::new(b.x, mid_y);
                                        painter.line_segment(
                                            [a, p1],
                                            Stroke::new(1.0, Color32::from_gray(160)),
                                        );
                                        painter.line_segment(
                                            [p1, p2],
                                            Stroke::new(1.0, Color32::from_gray(160)),
                                        );
                                        painter.line_segment(
                                            [p2, b],
                                            Stroke::new(1.0, Color32::from_gray(160)),
                                        );
                                    }
                                }
                            }

                            // 绘制节点圆点
                            for (idx, info) in &nodes_sorted {
                                let node_rect = rect_map.get(idx).copied().unwrap();
                                let resp = ui.interact(
                                    node_rect,
                                    egui::Id::new(format!("node_{}", idx)),
                                    egui::Sense::click(),
                                );
                                let center = node_rect.center();
                                // 当前节点高亮显示
                                if self.record.current_index() == Some(*idx) {
                                    painter.rect_filled(
                                        node_rect.expand(4.0),
                                        4.0,
                                        Color32::from_rgb(200, 230, 255),
                                    );
                                }
                                // 根据节点类型绘制不同颜色的圆点
                                // 1=黑棋, 2=白棋, _=其他（分支等）
                                match info.kind {
                                    1 => {
                                        painter.circle_filled(
                                            center,
                                            dot_size * 0.45,
                                            Color32::BLACK,
                                        );
                                    }
                                    2 => {
                                        painter.circle_filled(
                                            center,
                                            dot_size * 0.45,
                                            Color32::WHITE,
                                        );
                                        painter.circle_stroke(
                                            center,
                                            dot_size * 0.45,
                                            Stroke::new(1.0, Color32::BLACK),
                                        );
                                    }
                                    _ => {
                                        painter.circle_filled(
                                            center,
                                            dot_size * 0.25,
                                            Color32::from_gray(120),
                                        );
                                    }
                                }

                                // 点击节点跳转到该位置
                                if resp.clicked() {
                                    self.record.go_to_index(*idx);
                                    self.comment_edit = info.comment.clone().unwrap_or_default();
                                }

                                // 右键点击显示树面板上下文菜单
                                if resp.secondary_clicked() {
                                    self.tree_context_node = Some(*idx);
                                    self.tree_context_pos = node_rect.center();
                                    self.show_tree_context_menu = true;
                                }

                                // 绘制评论标签
                                if let Some(c) = &info.comment {
                                    painter.text(
                                        egui::pos2(
                                            node_rect.right() + 6.0,
                                            node_rect.center().y - 6.0,
                                        ),
                                        egui::Align2::LEFT_TOP,
                                        c.clone(),
                                        egui::FontId::proportional(12.0),
                                        Color32::BLACK,
                                    );
                                }
                            }
                        }); //scroll
                    },
                );
            } else {
                // 无树时保持原始棋盘居中显示
                let board_size = avail.width().min(avail.height());
                let center = avail.center();
                let min_pos = center - Vec2::splat(board_size * 0.5);
                let board_rect = egui::Rect::from_min_size(min_pos, Vec2::splat(board_size));

                let response = ui.allocate_rect(board_rect, egui::Sense::click());
                let board_rect = response.rect;

                let next_moves = if self.show_next_moves {
                    self.record.get_variation_moves()
                } else {
                    vec![]
                };
                let last_move = self.record.get_current_move_info().map(|(c, p, _)| (p, c));
                let moves_to_show = if self.show_move_numbers {
                    self.record.get_moves_to_current()
                } else {
                    vec![]
                };
                draw_board(
                    ui,
                    board_rect,
                    &self.record.board,
                    self.show_coords,
                    &next_moves,
                    last_move,
                    self.show_move_numbers,
                    &moves_to_show,
                    &self.record.get_marks(),
                );

                if response.clicked() && !self.show_context_window && !self.board_disabled {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if let Some(pt) =
                            screen_pos_to_point(board_rect, pos, self.record.board_size())
                        {
                            if !self.edit_mode {
                                return;
                            }

                            if self.placing_mode {
                                // 摆子模式：自由放置或移除棋子
                                let stones = self.record.get_stones();
                                if let Some(existing_color) = stones.get(&pt) {
                                    if *existing_color == self.placing_color {
                                        self.record.remove_stone(pt);
                                    } else {
                                        self.record.place_stone(pt, self.placing_color);
                                    }
                                } else {
                                    self.record.place_stone(pt, self.placing_color);
                                }
                            } else if self.marking_mode {
                                let marks = self.record.get_marks();
                                if let Some(existing) = marks.get(&pt) {
                                    if *existing == self.current_mark {
                                        self.record.remove_mark(pt);
                                    } else {
                                        self.record.set_mark(pt, self.current_mark);
                                    }
                                } else {
                                    self.record.set_mark(pt, self.current_mark);
                                }
                            } else {
                                let mut next_color = self.record.next_to_move();
                                if self.move_order_offset == 1 {
                                    next_color = next_color.opposite();
                                }
                                let mv = Move::new(next_color, pt);
                                if let Err(e) = self.record.add_move(mv) {
                                    self.show_illegal_move_popup = true;
                                    self.illegal_move_error = Some(format!("{:?}", e));
                                }
                            }
                        }
                    }
                }

                if response.secondary_clicked() && !self.show_context_window {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if let Some(pt) =
                            screen_pos_to_point(board_rect, pos, self.record.board_size())
                        {
                            self.context_node = self.record.find_move_at_point(pt);
                            self.context_point = Some(pt);
                            self.context_pos = pos;
                            self.show_context_window = true;
                        }
                    }
                }

                // 更新棋盘区域矩形，供滚轮事件判断
                self.board_rect = board_rect;
            }
        });
    }

    /// 底部状态栏：显示当前手数、下一步、提子数等信息
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("status").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Move: {}/{}",
                    self.record.current_move_number(),
                    self.record.total_moves()
                ));
                ui.separator();
                let mut next_color = self.record.next_to_move();
                if self.move_order_offset == 1 {
                    next_color = next_color.opposite();
                }
                ui.label(format!(
                    "Next: {}",
                    if next_color == Color::Black {
                        "Black"
                    } else {
                        "White"
                    }
                ));
                ui.separator();
                ui.label(format!(
                    "Captures - Black: {}  White: {}",
                    self.record.black_captures, self.record.white_captures
                ));
                ui.separator();
                ui.label(format!("Nodes: {}", self.record.tree.count_lived_nodes()));
                ui.separator();
                ui.label(format!(
                    "Edit: {}",
                    if self.edit_mode { "ON" } else { "OFF" }
                ));
                ui.separator();
                if self.marking_mode {
                    let marks_count = self.record.get_marks().len();
                    ui.label(
                        egui::RichText::new(format!(
                            "Mark: {:?} ({})",
                            self.current_mark, marks_count
                        ))
                        .color(Color32::from_rgb(200, 100, 100)),
                    );
                    ui.separator();
                }
                if ui.button("Comment").clicked() {
                    self.show_comment_panel = true;
                }
                ui.separator();
                if ui.button("Game Info").clicked() {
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
                    self.show_info_window = true;
                }
            });
        });
    }

    /// 游戏信息窗口：显示和编辑比赛信息
    fn info_window(&mut self, ctx: &egui::Context) {
        if !self.show_info_window {
            return;
        }

        self.board_disabled = true;

        dialog_window("Game Info")
            .resizable(true)
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_width(480.0);
                    ui.add_space(SPACING);

                    ui.heading(egui::RichText::new("Game Information").strong());
                    dialog_separator(ui);

                    section_label(ui, "Basic Info");
                    ui.add_space(6.0);
                    ui.group(|ui| {
                        ui.label("Title:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.info_game_name)
                                .desired_width(440.0),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Event:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_event)
                                    .desired_width(180.0),
                            );
                            ui.label("Round:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_round)
                                    .desired_width(100.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label("Place:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_place)
                                    .desired_width(200.0),
                            );
                            ui.label("Date:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_date)
                                    .desired_width(140.0),
                            );
                        });
                    });

                    dialog_separator(ui);
                    section_label(ui, "Players");
                    ui.add_space(6.0);
                    ui.group(|ui| {
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Black:");
                                ui.text_edit_singleline(&mut self.info_black);
                                ui.label("Rank:");
                                ui.text_edit_singleline(&mut self.info_black_rank);
                                ui.label("Team:");
                                ui.text_edit_singleline(&mut self.info_black_team);
                            });
                            ui.add_space(20.0);
                            ui.vertical(|ui| {
                                ui.label("White:");
                                ui.text_edit_singleline(&mut self.info_white);
                                ui.label("Rank:");
                                ui.text_edit_singleline(&mut self.info_white_rank);
                                ui.label("Team:");
                                ui.text_edit_singleline(&mut self.info_white_team);
                            });
                        });
                    });

                    dialog_separator(ui);
                    section_label(ui, "Game Settings");
                    ui.add_space(6.0);
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Rules:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_rules)
                                    .desired_width(120.0),
                            );
                            ui.label("Komi:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_komi).desired_width(80.0),
                            );
                            ui.label("Handicap:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_handicap)
                                    .desired_width(60.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label("Result:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_result)
                                    .desired_width(200.0),
                            );
                        });
                    });

                    dialog_separator(ui);
                    section_label(ui, "User");
                    ui.add_space(6.0);
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("User:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_user)
                                    .desired_width(380.0),
                            );
                        });
                    });

                    ui.add_space(SECTION_SPACING);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if styled_button(ui, "Close", false).clicked() {
                                self.show_info_window = false;
                            }
                            if styled_button(ui, "Save", true).clicked() {
                                let info = go_game::record::GameInfo {
                                    game_name: if self.info_game_name.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_game_name.clone())
                                    },
                                    black: if self.info_black.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_black.clone())
                                    },
                                    black_rank: if self.info_black_rank.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_black_rank.clone())
                                    },
                                    white: if self.info_white.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_white.clone())
                                    },
                                    white_rank: if self.info_white_rank.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_white_rank.clone())
                                    },
                                    event: if self.info_event.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_event.clone())
                                    },
                                    round: if self.info_round.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_round.clone())
                                    },
                                    place: if self.info_place.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_place.clone())
                                    },
                                    date: if self.info_date.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_date.clone())
                                    },
                                    komi: if self.info_komi.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_komi.clone())
                                    },
                                    result: if self.info_result.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_result.clone())
                                    },
                                    rules: if self.info_rules.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_rules.clone())
                                    },
                                    handicap: if self.info_handicap.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_handicap.clone())
                                    },
                                    black_team: if self.info_black_team.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_black_team.clone())
                                    },
                                    white_team: if self.info_white_team.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_white_team.clone())
                                    },
                                    user: if self.info_user.is_empty() {
                                        None
                                    } else {
                                        Some(self.info_user.clone())
                                    },
                                };
                                self.record.set_game_info(&info);
                                self.show_info_window = false;
                            }
                        });
                    });
                    ui.add_space(SPACING);
                });
            });
    }

    /// 错误信息窗口
    fn error_window(&mut self, ctx: &egui::Context) {
        if !self.show_error_window {
            return;
        }

        dialog_window("Error").resizable(false).show(ctx, |ui| {
            ui.add_space(SPACING);
            ui.label(
                egui::RichText::new(&self.error_message)
                    .color(Color32::from_rgb(180, 50, 50))
                    .size(14.0),
            );
            ui.add_space(SECTION_SPACING);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if styled_button(ui, "OK", true).clicked() {
                        self.show_error_window = false;
                        self.error_message = String::new();
                    }
                });
            });
            ui.add_space(SPACING);
        });
    }

    /// 非法落子弹窗提示
    fn illegal_move_popup(&mut self, ui: &mut egui::Ui) {
        if !self.show_illegal_move_popup {
            return;
        }

        self.board_disabled = true;

        dialog_window("Illegal Move")
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.add_space(SPACING);
                ui.label(
                    egui::RichText::new(
                        self.illegal_move_error
                            .as_deref()
                            .unwrap_or("Unknown error"),
                    )
                    .color(Color32::from_rgb(200, 100, 50))
                    .size(14.0),
                );
                ui.add_space(SECTION_SPACING);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if styled_button(ui, "OK", true).clicked() {
                            self.show_illegal_move_popup = false;
                            self.illegal_move_error = None;
                        }
                    });
                });
                ui.add_space(SPACING);
            });
    }

    /// 右键上下文菜单
    fn context_menu(&mut self, ctx: &egui::Context) {
        if !self.show_context_window {
            return;
        }

        let node_idx = self.context_node;

        egui::Window::new("Move Options")
            .default_pos(self.context_pos)
            .show(ctx, |ui| {
                ui.add_space(SPACING);
                if let Some(pt) = self.context_point {
                    let board_size = self.record.board_size();
                    ui.label(
                        egui::RichText::new(format!("Position: {}", pt.to_gtp(board_size)))
                            .size(14.0),
                    );
                    ui.add_space(SPACING);
                }
                if let Some(idx) = node_idx {
                    ui.label(format!("Node: {}", idx));
                    ui.add_space(SPACING);
                }
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(idx) = node_idx {
                            if styled_button(ui, "Go to", true).clicked() {
                                self.record.go_to_index(idx);
                                self.context_node = None;
                                self.context_point = None;
                                self.show_context_window = false;
                                ui.close();
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new("Cancel")
                                    .min_size(Vec2::new(80.0, BUTTON_HEIGHT)),
                            )
                            .clicked()
                        {
                            self.context_node = None;
                            self.show_context_window = false;
                            ui.close();
                        }
                    });
                });
                ui.add_space(SPACING);
            });
    }

    /// 树面板节点右键上下文菜单
    fn tree_context_menu(&mut self, ctx: &egui::Context) {
        if !self.show_tree_context_menu {
            return;
        }

        let node_idx = self.tree_context_node;

        egui::Window::new("Tree Options")
            .default_pos(self.tree_context_pos)
            .show(ctx, |ui| {
                ui.add_space(SPACING);
                if let Some(idx) = node_idx {
                    ui.label(format!("Node: {}", idx));
                    ui.add_space(SPACING);
                }
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(idx) = node_idx {
                            if styled_button(ui, "Go to", true).clicked() {
                                self.record.go_to_index(idx);
                                self.comment_edit = self
                                    .record
                                    .all_nodes()
                                    .into_iter()
                                    .find(|(i, _)| *i == idx)
                                    .map(|(_, info)| info.comment.unwrap_or_default())
                                    .unwrap_or_default();
                                self.tree_context_node = None;
                                self.show_tree_context_menu = false;
                                ui.close();
                            }
                        }
                        if let Some(idx) = node_idx {
                            if !self.record.is_root(idx) && self.edit_mode {
                                if styled_button(ui, "Delete Subtree", true).clicked() {
                                    self.confirm_delete_node = Some(idx);
                                    self.show_delete_confirm = true;
                                    self.tree_context_node = None;
                                    self.show_tree_context_menu = false;
                                    ui.close();
                                }
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new("Cancel")
                                    .min_size(Vec2::new(80.0, BUTTON_HEIGHT)),
                            )
                            .clicked()
                        {
                            self.tree_context_node = None;
                            self.show_tree_context_menu = false;
                            ui.close();
                        }
                    });
                });
                ui.add_space(SPACING);
            });
    }

    /// 删除确认对话框
    fn delete_confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_delete_confirm {
            return;
        }

        self.board_disabled = true;

        let mut close_dialog = false;

        dialog_window("Confirm Delete")
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(SPACING);
                ui.label(
                    egui::RichText::new("Are you sure you want to delete this subtree?").size(14.0),
                );
                ui.label(
                    egui::RichText::new("This action cannot be undone.")
                        .size(12.0)
                        .color(Color32::from_gray(140)),
                );
                ui.add_space(SECTION_SPACING);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if styled_button(ui, "Cancel", false).clicked() {
                            close_dialog = true;
                        }
                        if styled_button(ui, "Delete", true).clicked() {
                            if let Some(idx) = self.confirm_delete_node {
                                if let Err(e) = self.record.delete_subtree(idx) {
                                    self.error_message = format!("Delete failed: {}", e);
                                    self.show_error_window = true;
                                }
                            }
                            close_dialog = true;
                        }
                    });
                });
                ui.add_space(SPACING);
            });

        if close_dialog {
            self.show_delete_confirm = false;
            self.confirm_delete_node = None;
        }
    }

    /// 新建游戏对话框
    fn new_game_dialog(&mut self, ui: &mut egui::Ui) {
        if !self.show_new_game_dialog {
            return;
        }

        self.board_disabled = true;

        let mut close_dialog = false;

        dialog_window("New Game")
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.set_width(340.0);
                ui.add_space(SPACING);

                section_label(ui, "Board Size");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for size in &[19u8, 13, 9] {
                        if ui
                            .radio(
                                self.new_game_board_size == *size,
                                format!("{}x{}", size, size),
                            )
                            .clicked()
                        {
                            self.new_game_board_size = *size;
                        }
                    }
                });

                dialog_separator(ui);
                section_label(ui, "Rules");
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let rules_list = ["Japanese", "Chinese", "AGA", "New Zealand"];
                    for rule in &rules_list {
                        if ui.radio(self.new_game_rules == *rule, *rule).clicked() {
                            self.new_game_rules = rule.to_string();
                            if !self.new_game_komi_edited {
                                self.new_game_komi = default_komi(rule).to_string();
                            }
                        }
                    }
                });

                dialog_separator(ui);
                section_label(ui, "Komi");
                ui.add_space(6.0);
                ui.text_edit_singleline(&mut self.new_game_komi);

                dialog_separator(ui);
                section_label(ui, "Handicap");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let handicaps = [0u8, 2, 3, 4, 5];
                    for &h in &handicaps {
                        let label = if h == 0 {
                            "None"
                        } else {
                            &format!("{} stones", h)
                        };
                        if ui.radio(self.new_game_handicap == h, label).clicked() {
                            self.new_game_handicap = h;
                            if h > 0 && !self.new_game_komi_edited {
                                self.new_game_komi = "0.5".to_string();
                            }
                        }
                    }
                });

                ui.add_space(SECTION_SPACING);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if styled_button(ui, "Cancel", false).clicked() {
                            close_dialog = true;
                        }
                        if styled_button(ui, "Create", true).clicked() {
                            if self.new_game_from_tree_selector {
                                self.record.add_root(
                                    self.new_game_board_size,
                                    &self.new_game_rules,
                                    &self.new_game_komi,
                                    self.new_game_handicap,
                                );
                                self.scroll_to_node = self.record.current_index();
                                self.sync_comment_edit();
                            } else {
                                let mut record = GoRecord::new(self.new_game_board_size);
                                if self.new_game_handicap > 0 {
                                    record = record.handicap(self.new_game_handicap);
                                }
                                self.record = record;
                                self.marking_mode = false;
                                self.placing_mode = false;
                                self.record.set_root_property(
                                    go_game::Property::GM,
                                    vec!["1".to_string()],
                                );
                                self.record.set_root_property(
                                    go_game::Property::FF,
                                    vec!["4".to_string()],
                                );
                                self.record.set_root_property(
                                    go_game::Property::SZ,
                                    vec![self.new_game_board_size.to_string()],
                                );
                                self.record.set_root_property(
                                    go_game::Property::RU,
                                    vec![self.new_game_rules.clone()],
                                );
                                self.record.set_root_property(
                                    go_game::Property::KM,
                                    vec![self.new_game_komi.clone()],
                                );
                                if self.new_game_handicap > 0 {
                                    self.record.set_root_property(
                                        go_game::Property::HA,
                                        vec![self.new_game_handicap.to_string()],
                                    );
                                }

                                self.record.first();
                                self.info_game_name.clear();
                                self.info_black.clear();
                                self.info_black_rank.clear();
                                self.info_white.clear();
                                self.info_white_rank.clear();
                                self.info_event.clear();
                                self.info_round.clear();
                                self.info_place.clear();
                                self.info_date.clear();
                                self.info_result.clear();
                                self.info_komi = self.new_game_komi.clone();
                                self.info_rules = self.new_game_rules.clone();
                                self.info_handicap = if self.new_game_handicap > 0 {
                                    self.new_game_handicap.to_string()
                                } else {
                                    String::new()
                                };
                                self.info_black_team.clear();
                                self.info_white_team.clear();
                                self.info_user.clear();
                                self.comment_edit.clear();
                            }
                            close_dialog = true;
                        }
                    });
                });
                ui.add_space(SPACING);
            });

        if close_dialog {
            self.show_new_game_dialog = false;
            self.new_game_from_tree_selector = false;
        }
    }

    /// 树选择对话框
    fn tree_selector_dialog(&mut self, ui: &mut egui::Ui) {
        if !self.show_tree_selector {
            return;
        }

        self.board_disabled = true;

        let roots: Vec<usize> = self.record.get_roots().to_vec();
        let current_root = self.record.get_current_root();

        dialog_window("Select Tree")
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.set_width(280.0);
                ui.add_space(SPACING);

                section_label(ui, "Choose a tree to load:");
                ui.add_space(8.0);

                for (i, &root_idx) in roots.iter().enumerate() {
                    let is_current = Some(root_idx) == current_root;
                    let label = format!("Tree {}", i + 1);

                    if ui.selectable_label(is_current, &label).clicked() {
                        self.record.switch_to_root(root_idx);
                        self.scroll_to_node = self.record.current_index();
                        self.sync_comment_edit();
                        self.show_tree_selector = false;
                    }
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Add Tree").clicked() {
                        self.show_tree_selector = false;
                        self.new_game_from_tree_selector = true;
                        self.show_new_game_dialog = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_tree_selector = false;
                    }
                });
            });
    }
}

/// 在 UI 上绘制棋盘
///
/// # 参数说明
/// - `rect`: 棋盘绘制区域
/// - `board`: 棋盘数据
/// - `show_coords`: 是否显示坐标
/// - `next_moves`: 下一步可落子位置提示（半透明棋子）
/// - `last_move`: 最后落子位置（红色高亮圈）
/// - `show_move_numbers`: 是否显示手数
/// - `moves_to_show`: 要显示手数的棋子列表
/// - `board_marks`: 棋盘标记
fn draw_board(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    board: &Board,
    show_coords: bool,
    next_moves: &[(Color, Option<Point>)],
    last_move: Option<(Option<Point>, Color)>,
    show_move_numbers: bool,
    moves_to_show: &[(Color, Option<Point>, usize)],
    board_marks: &HashMap<Point, StoneMark>,
) {
    let painter = ui.painter_at(rect);
    let size = board.size as usize;

    // 绘制棋盘背景（木纹色）
    painter.rect_filled(rect, 0.0, Color32::from_rgb(230, 190, 120));

    // 计算棋盘内边距和绘制区域
    let pad = (rect.width() * 0.05).clamp(5.0, 40.0);
    let inner_rect = rect.shrink(2.0);
    let drawing_rect = egui::Rect::from_min_max(
        inner_rect.min + egui::vec2(pad, pad),
        inner_rect.max - egui::vec2(pad, pad),
    );
    let cell = drawing_rect.width() / ((size as f32 - 1.0).max(1.0));

    // 绘制网格线
    for i in 0..size {
        let x = drawing_rect.left() + i as f32 * cell;
        let y = drawing_rect.top() + i as f32 * cell;
        painter.line_segment(
            [
                egui::pos2(x, drawing_rect.top()),
                egui::pos2(x, drawing_rect.bottom()),
            ],
            Stroke::new(1.2, Color32::BLACK),
        );
        painter.line_segment(
            [
                egui::pos2(drawing_rect.left(), y),
                egui::pos2(drawing_rect.right(), y),
            ],
            Stroke::new(1.2, Color32::BLACK),
        );
    }

    // 绘制星位（天元和四个角的星）
    let star_points = match size {
        19 => vec![3, 9, 15], // 4-4、4-10、10-4、10-10、天元
        13 => vec![3, 9],     // 4-4、4-10、10-4、10-10
        9 => vec![2, 6],      // 3-3、3-7、7-3、7-7
        _ => vec![],
    };
    for &sx in &star_points {
        for &sy in &star_points {
            if sx < size && sy < size {
                let cx = drawing_rect.left() + sx as f32 * cell;
                let cy = drawing_rect.top() + sy as f32 * cell;
                let star_radius = cell * 0.08;
                painter.circle_filled(egui::pos2(cx, cy), star_radius, Color32::BLACK);
            }
        }
    }

    // 坐标标签
    if show_coords {
        let font_id = egui::FontId::proportional((cell * 0.35).max(1.0));
        let offset = cell * 0.15;
        // 横坐标（A-T，跳过 I）
        for x in 0..size {
            let cx = drawing_rect.left() + x as f32 * cell;
            let label = if x >= 8 {
                ((b'A' + x as u8 + 1) as char).to_string()
            } else {
                ((b'A' + x as u8) as char).to_string()
            };
            painter.text(
                egui::pos2(cx, drawing_rect.bottom() + offset * 2.0),
                egui::Align2::CENTER_CENTER,
                label,
                font_id.clone(),
                Color32::BLACK,
            );
        }
        // 纵坐标（从上到下递增）
        for y in 0..size {
            let cy = drawing_rect.top() + y as f32 * cell;
            let label = (size - y).to_string();
            painter.text(
                egui::pos2(drawing_rect.right() + offset, cy),
                egui::Align2::LEFT_CENTER,
                label,
                font_id.clone(),
                Color32::BLACK,
            );
        }
    }

    // 绘制所有棋子
    for y in 0..size {
        for x in 0..size {
            let pt = Point {
                x: x as u8,
                y: y as u8,
            };
            if let Some(col) = board.get(pt) {
                let cx = drawing_rect.left() + x as f32 * cell;
                let cy = drawing_rect.top() + y as f32 * cell;
                let radius = cell * 0.42;
                match col {
                    Color::Black => {
                        painter.circle_filled(egui::pos2(cx, cy), radius, Color32::from_gray(10));
                    }
                    Color::White => {
                        painter.circle_filled(egui::pos2(cx, cy), radius, Color32::from_gray(240));
                        painter.circle_stroke(
                            egui::pos2(cx, cy),
                            radius,
                            Stroke::new(1.0, Color32::BLACK),
                        );
                    }
                }
            }
        }
    }

    // 绘制下一步提示（半透明棋子，跳过 pass）
    for &(col, pt_opt) in next_moves {
        if let Some(pt) = pt_opt {
            let cx = drawing_rect.left() + pt.x as f32 * cell;
            let cy = drawing_rect.top() + pt.y as f32 * cell;
            let radius = cell * 0.42;
            match col {
                Color::Black => {
                    let base = Color32::from_gray(10);
                    painter.circle_filled(egui::pos2(cx, cy), radius, base.gamma_multiply(0.4));
                }
                Color::White => {
                    let base = Color32::from_gray(240);
                    painter.circle_filled(egui::pos2(cx, cy), radius, base.gamma_multiply(0.4));
                    painter.circle_stroke(
                        egui::pos2(cx, cy),
                        radius,
                        Stroke::new(1.0, Color32::GRAY),
                    );
                }
            }
        }
    }

    // 独立绘制最后落子高亮（红色圆圈），不受 show_move_numbers 影响
    if let Some((Some(lp), _)) = last_move {
        let cx = drawing_rect.left() + lp.x as f32 * cell;
        let cy = drawing_rect.top() + lp.y as f32 * cell;
        let radius = cell * 0.42;
        painter.circle_stroke(
            egui::pos2(cx, cy),
            radius * 1.15,
            Stroke::new(2.0, Color32::from_rgb(220, 50, 50)),
        );
    }

    // 绘制手数（仅对有效位置，即棋盘上仍有棋子的位置）
    if show_move_numbers {
        for &(col, pt_opt, move_num) in moves_to_show {
            if let Some(pt) = pt_opt {
                if board.get(pt) == Some(col) {
                    let cx = drawing_rect.left() + pt.x as f32 * cell;
                    let cy = drawing_rect.top() + pt.y as f32 * cell;
                    let font_size = (cell * 0.4).max(8.0);
                    let font_id = egui::FontId::proportional(font_size);
                    let text = move_num.to_string();
                    let text_color = if col == Color::Black {
                        Color32::WHITE
                    } else {
                        Color32::BLACK
                    };
                    painter.text(
                        egui::pos2(cx, cy),
                        egui::Align2::CENTER_CENTER,
                        text,
                        font_id,
                        text_color,
                    );
                }
            }
        }
    }

    // 绘制棋盘标记
    for (pt, mark) in board_marks {
        let cx = drawing_rect.left() + pt.x as f32 * cell;
        let cy = drawing_rect.top() + pt.y as f32 * cell;
        let mark_size = cell * 0.35;

        match mark {
            StoneMark::Circle => {
                painter.circle_stroke(
                    egui::pos2(cx, cy),
                    mark_size,
                    Stroke::new(2.5, Color32::from_rgb(220, 50, 50)),
                );
            }
            StoneMark::Triangle => {
                let p1 = egui::pos2(cx, cy - mark_size);
                let p2 = egui::pos2(cx - mark_size * 0.866, cy + mark_size * 0.5);
                let p3 = egui::pos2(cx + mark_size * 0.866, cy + mark_size * 0.5);
                painter.add(egui::Shape::convex_polygon(
                    vec![p1, p2, p3],
                    Color32::from_rgb(50, 120, 220),
                    Stroke::new(2.5, Color32::from_rgb(50, 120, 220)),
                ));
            }
            StoneMark::Square => {
                let half = mark_size * 0.8;
                let p1 = egui::pos2(cx - half, cy - half);
                let p2 = egui::pos2(cx + half, cy - half);
                let p3 = egui::pos2(cx + half, cy + half);
                let p4 = egui::pos2(cx - half, cy + half);
                painter.add(egui::Shape::convex_polygon(
                    vec![p1, p2, p3, p4],
                    Color32::from_rgb(50, 180, 50).linear_multiply(0.0),
                    Stroke::new(2.5, Color32::from_rgb(50, 180, 50)),
                ));
            }
            StoneMark::XMark => {
                let offset = mark_size * 0.7;
                painter.line_segment(
                    [
                        egui::pos2(cx - offset, cy - offset),
                        egui::pos2(cx + offset, cy + offset),
                    ],
                    Stroke::new(3.0, Color32::from_rgb(200, 50, 50)),
                );
                painter.line_segment(
                    [
                        egui::pos2(cx + offset, cy - offset),
                        egui::pos2(cx - offset, cy + offset),
                    ],
                    Stroke::new(3.0, Color32::from_rgb(200, 50, 50)),
                );
            }
            StoneMark::Letter(idx) => {
                let letter = if *idx < 26 {
                    (b'A' + *idx as u8) as char
                } else {
                    (b'a' + (*idx - 26) as u8) as char
                };
                let font_size = (cell * 0.5).max(10.0);
                let font_id = egui::FontId::proportional(font_size);
                painter.text(
                    egui::pos2(cx, cy),
                    egui::Align2::CENTER_CENTER,
                    letter.to_string(),
                    font_id,
                    Color32::from_rgb(50, 100, 200),
                );
            }
        }
    }
}

/// 将屏幕坐标转换为棋盘坐标
///
/// # 返回值
/// - `Some(Point)`: 棋盘上的有效落点
/// - `None`: 超出棋盘区域
fn screen_pos_to_point(rect: egui::Rect, pos: egui::Pos2, size: u8) -> Option<Point> {
    let pad = (rect.width() * 0.05).clamp(5.0, 40.0);
    let inner_rect = rect.shrink(2.0);
    let drawing_rect = egui::Rect::from_min_max(
        inner_rect.min + egui::vec2(pad, pad),
        inner_rect.max - egui::vec2(pad, pad),
    );
    if !drawing_rect.contains(pos) {
        return None;
    }
    let cell = drawing_rect.width() / ((size as f32 - 1.0).max(1.0));
    let fx = (pos.x - drawing_rect.left()) / cell;
    let fy = (pos.y - drawing_rect.top()) / cell;
    let xi = fx.round() as i32;
    let yi = fy.round() as i32;
    if xi >= 0 && yi >= 0 && (xi as u8) < size && (yi as u8) < size {
        Some(Point {
            x: xi as u8,
            y: yi as u8,
        })
    } else {
        None
    }
}

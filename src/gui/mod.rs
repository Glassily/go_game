//! # GUI - 围棋编辑器界面
//!
//! 基于 egui 的围棋棋谱编辑界面。
//!
//! 主要将辅助绘制函数拆分到子模块，保持界面行为不变。

use eframe::egui;

use go_game::model::{Color, Point};
use go_game::record::{GoRecord, StoneMark, default_komi};

mod board;
mod event;
mod files;
mod helpers;
mod panels;

const BUTTON_HEIGHT: f32 = 32.0;
const SPACING: f32 = 12.0;
const SECTION_SPACING: f32 = 16.0;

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
    /// 右键上下文窗口序列号（用于生成不持久化的窗口 ID）
    context_window_seq: u64,
    /// 树面板右键菜单选中的节点索引
    tree_context_node: Option<usize>,
    /// 树面板右键菜单位置
    tree_context_pos: egui::Pos2,
    /// 是否显示树面板右键菜单
    show_tree_context_menu: bool,
    /// 树上下文窗口序列号（用于生成不持久化的窗口 ID）
    tree_window_seq: u64,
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
    /// 未保存修改询问对话框
    show_unsaved_dialog: bool,
    /// 未保存修改询问后应继续的操作（打开/新建/退出）
    pending_file_action: Option<files::PendingFileAction>,
    /// 是否已在保存/放弃后允许真正关闭窗口
    allow_close: bool,
    /// 当前已设置的窗口标题，避免每帧发送 Title 命令
    last_window_title: String,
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
            context_window_seq: 0,
            tree_context_node: None,
            tree_context_pos: egui::pos2(0.0, 0.0),
            show_tree_context_menu: false,
            tree_window_seq: 0,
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
            show_unsaved_dialog: false,
            pending_file_action: None,
            allow_close: false,
            last_window_title: String::new(),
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

    /// 当前界面状态下下一手应使用的颜色。
    ///
    /// `Swap` 只交换开局先手方，不能把后续每一手都翻转；让子棋和显式
    /// `PL` 也由记录层统一决定行棋方。
    pub(super) fn next_move_color(&self) -> Color {
        let color = self.record.next_to_move();
        if self.move_order_offset == 1 && self.record.current_move_number() == 0 {
            color.opposite()
        } else {
            color
        }
    }

    pub(super) fn toggle_placing_mode(&mut self) {
        if !self.edit_mode {
            return;
        }
        self.placing_mode = !self.placing_mode;
        if self.placing_mode {
            self.marking_mode = false;
            self.placing_color = self.next_move_color();
        }
    }

    pub(super) fn toggle_marking_mode(&mut self) {
        if !self.edit_mode {
            return;
        }
        self.marking_mode = !self.marking_mode;
        if self.marking_mode {
            self.placing_mode = false;
            self.show_mark_panel = true;
        }
    }

    pub(super) fn add_pass_move(&mut self) {
        if !self.edit_mode {
            return;
        }
        let mv = go_game::Move::pass(self.next_move_color());
        if let Err(error) = self.record.add_move(mv) {
            self.show_illegal_move_popup = true;
            self.illegal_move_error = Some(format!("{:?}", error));
        } else {
            self.scroll_to_node = self.record.current_index();
            self.sync_comment_edit();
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
            || self.show_tree_selector
            || self.show_unsaved_dialog;
        if !any_dialog_open {
            self.board_disabled = false;
        }

        event::handle_input(self, ui.ctx());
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
        self.unsaved_changes_dialog(ui.ctx());
        self.handle_close_request(ui.ctx());
        self.update_window_title(ui.ctx());
    }
}

// 下面的方法全部保留在本文件以减少大范围变动，仅把辅助绘制与坐标换算拆分到子模块
impl GoGui {
    /// 顶部面板：包含菜单栏和导航按钮
    fn top_panel(&mut self, ui: &mut egui::Ui) {
        panels::top_panel(self, ui);
    }

    /// 中央面板：包含棋盘和可选的游戏树
    fn central_panel(&mut self, ui: &mut egui::Ui) {
        panels::central_panel(self, ui);
    }

    /// 底部状态栏：显示当前手数、下一步、提子数等信息
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        panels::status_bar(self, ui);
    }

    /// 游戏信息窗口：显示和编辑比赛信息
    fn info_window(&mut self, ctx: &egui::Context) {
        panels::info_window(self, ctx);
    }

    /// 错误信息窗口
    fn error_window(&mut self, ctx: &egui::Context) {
        panels::error_window(self, ctx);
    }

    /// 非法落子弹窗提示
    fn illegal_move_popup(&mut self, ui: &mut egui::Ui) {
        panels::illegal_move_popup(self, ui);
    }

    /// 右键上下文菜单
    fn context_menu(&mut self, ctx: &egui::Context) {
        panels::context_menu(self, ctx);
    }

    /// 树面板节点右键上下文菜单
    fn tree_context_menu(&mut self, ctx: &egui::Context) {
        panels::tree_context_menu(self, ctx);
    }

    /// 删除确认对话框
    fn delete_confirm_dialog(&mut self, ctx: &egui::Context) {
        panels::delete_confirm_dialog(self, ctx);
    }

    /// 新建游戏对话框
    fn new_game_dialog(&mut self, ui: &mut egui::Ui) {
        panels::new_game_dialog(self, ui);
    }

    /// 树选择对话框
    fn tree_selector_dialog(&mut self, ui: &mut egui::Ui) {
        panels::tree_selector_dialog(self, ui);
    }
}

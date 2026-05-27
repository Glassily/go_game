//! # Record - 对局记录模块
//!
//! 提供完整的围棋对局管理功能。
//!
//! # 核心功能
//! - **着法管理**：添加着法、自动合法性检查
//! - **撤销重做**：完整的撤销/重做历史记录
//! - **棋盘状态**：根据游戏树自动重建当前局面
//! - **让子棋**：支持 2-9 子让子棋
//! - **摆子模式**：通过 `place_stone()` 自由放置棋子
//! - **标记系统**：通过 `set_mark()` 添加视觉标记
//! - **SGF 导入导出**：支持多种编码的 SGF 文件
//!
//! # 主要类型
//! - [`GoRecord`]：对局记录核心结构
//! - [`GameInfo`]：对局元数据（棋手、日期、规则等）
//! - [`NodeInfo`]：游戏树节点信息
//! - [`StoneMark`]：棋盘标记类型枚举

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use chardetng::EncodingDetector;
use chardetng::Iso2022JpDetection;

use crate::Node;
use crate::board::Board;
use crate::model::{Color, Move, Point};
use crate::sgf::{GameTree, Property, parse};

// 文件 I/O 和解析错误现在使用 crate::GoError 统一表示

/// 棋盘标记类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoneMark {
    Circle,
    Triangle,
    Square,
    XMark,
    Letter(usize),
}

// ============================================================================
// GoRecord：对局记录核心结构
// ============================================================================

/// 围棋对局记录
///
/// 管理完整的围棋对局数据，包括：
/// - 游戏树结构（包含所有节点、着法和属性）
/// - 当前节点位置（用于导航）
/// - 棋盘状态（当前局面）
/// - 提子计数（用于计算胜负）
/// - 历史记录（撤销/重做支持）
pub struct GoRecord {
    /// 游戏树，包含所有节点、着法和元数据
    pub tree: GameTree,
    /// 当前节点索引，None 表示在根节点之前
    current_idx: Option<usize>,
    /// 当前树根节点索引
    current_root: Option<usize>,
    /// 当前棋盘状态
    pub board: Board,
    /// 黑方提子数（白方被吃的子数）
    pub black_captures: usize,
    /// 白方提子数（黑方被吃的子数）
    pub white_captures: usize,
    /// 撤销历史栈，每项保存 (树快照, 节点索引)
    history: Vec<(GameTree, Option<usize>)>,
    /// 重做历史栈
    future: Vec<(GameTree, Option<usize>)>,
    /// 当前劫点位置（用于防止即时劫）
    ko_point: Option<Point>,
    /// 当前下一步该谁走
    next_to_move: Color,
}

impl Default for GoRecord {
    fn default() -> Self {
        Self::new(19)
    }
}

impl GoRecord {
    // ========================================================================
    // 构造方法
    // ========================================================================

    /// 创建指定棋盘大小的空对局记录
    ///
    /// 初始化一个包含基本属性的根节点：
    /// - GM[1]：围棋
    /// - FF[4]：SGF 第4版格式
    /// - SZ[size]：棋盘大小
    /// - RU[Japanese]：日本规则（默认）
    /// - KM[6.5]：6.5目贴目（默认）
    pub fn new(size: u8) -> Self {
        let mut root_data = HashMap::new();
        root_data.insert(Property::GM, vec!["1".to_string()]);
        root_data.insert(Property::FF, vec!["4".to_string()]);
        root_data.insert(Property::SZ, vec![size.to_string()]);
        root_data.insert(Property::RU, vec!["Japanese".to_string()]);
        root_data.insert(Property::KM, vec!["6.5".to_string()]);

        let tree = GameTree::from(root_data);
        let current_idx = tree.get_roots().first().copied();
        let current_root = current_idx;

        Self {
            tree,
            current_idx,
            current_root,
            board: Board::new(size),
            black_captures: 0,
            white_captures: 0,
            history: Vec::new(),
            future: Vec::new(),
            ko_point: None,
            next_to_move: Color::Black,
        }
    }

    /// 获取第一个根节点索引
    fn get_first_root(&self) -> Option<usize> {
        self.tree.get_roots().first().copied()
    }

    /// 创建指定让子数的对局（链式调用风格）
    ///
    /// # 示例
    /// ```ignore
    /// use go_game::record::GoRecord;
    /// let record = GoRecord::new(19).handicap(2);
    /// ```
    pub fn handicap(mut self, handicap: u8) -> Self {
        self.set_handicap(handicap);
        self
    }

    // ========================================================================
    // 棋盘与让子设置
    // ========================================================================

    /// 设置让子数并更新棋盘
    ///
    /// 让子规则：
    /// - handicap <= 1：分先棋，黑先行
    /// - handicap >= 2：让子棋，白先行，在星位放置黑子
    fn set_handicap(&mut self, handicap: u8) {
        let size = self.board.size;

        if handicap > 1 {
            // 让子棋：在星位放置黑子，设置贴目为 0.5
            let star_points = Self::get_handicap_points(handicap, size);
            self.board = Self::setup_board(size, handicap);
            self.set_root_property(Property::HA, vec![handicap.to_string()]);

            let ab_values: Vec<String> = star_points
                .iter()
                .filter(|pt| pt.is_valid(size))
                .map(|pt| pt.to_sgf())
                .collect();
            self.set_root_property(Property::AB, ab_values);
            self.set_root_property(Property::KM, vec!["0.5".to_string()]);
        } else {
            self.board = Board::new(size);
            if let Some(root) = self.get_first_root() {
                if let Some(node) = self.tree.get_node_mut(root) {
                    node.data.remove(&Property::HA);
                    node.data.remove(&Property::AB);
                }
            }
        }

        // 同步棋盘状态
        if self.current_idx.is_some() {
            self.rebuild_board_to(self.current_idx);
        }
        self.next_to_move = self.calculate_next_to_move();
    }

    /// 根据让子数设置棋盘初始局面
    fn setup_board(size: u8, handicap: u8) -> Board {
        if handicap <= 1 {
            return Board::new(size);
        }

        let mut board = Board::new(size);
        let star_points = Self::get_handicap_points(handicap, size);
        for pt in star_points {
            if pt.is_valid(size) {
                board.set(pt, Color::Black);
            }
        }
        board
    }

    /// 获取让子点坐标列表（星位）
    ///
    /// 不同棋盘大小的星位偏移：
    /// - 9x9 及以下：偏移 2
    /// - 10x10 及以上：偏移 3
    fn get_handicap_points(handicap: u8, size: u8) -> Vec<Point> {
        let offset = if size > 9 { 3 } else { 2 };
        let x1 = size - 1 - offset;
        let y1 = offset;
        let x2 = offset;
        let y2 = size - 1 - offset;
        let x3 = offset;
        let y3 = offset;
        let x4 = size - 1 - offset;
        let y4 = size - 1 - offset;
        let x5 = size / 2;
        let y5 = size / 2;

        match handicap {
            2 => vec![Point::new(x1, y1), Point::new(x2, y2)],
            3 => vec![Point::new(x1, y1), Point::new(x2, y2), Point::new(x3, y3)],
            4 => vec![
                Point::new(x1, y1),
                Point::new(x2, y2),
                Point::new(x3, y3),
                Point::new(x4, y4),
            ],
            5 => vec![
                Point::new(x1, y1),
                Point::new(x2, y2),
                Point::new(x3, y3),
                Point::new(x4, y4),
                Point::new(x5, y5),
            ],
            _ => Vec::new(),
        }
    }

    /// 获取让子数
    pub fn get_handicap(&self) -> u8 {
        self.get_current_root()
            .and_then(|idx| self.tree.get_node(idx))
            .and_then(|n| n.get_first(&Property::HA))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }

    // ========================================================================
    // 导航方法
    // ========================================================================

    /// 获取当前节点索引
    pub fn current_index(&self) -> Option<usize> {
        self.current_idx
    }

    /// 移动到上一个节点（父节点）
    pub fn prev(&mut self) {
        if let Some(c) = self.current_idx {
            let parent = self.tree.get_parent(c);
            self.current_idx = parent;
            if parent
                .map(|p| self.tree.get_roots().contains(&p))
                .unwrap_or(false)
            {
                self.current_root = parent;
            }
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 移动到下一个节点（主变体分支）
    pub fn next(&mut self) {
        if let Some(c) = self.current_idx {
            let ch = self.tree.get_children(c);
            if !ch.is_empty() {
                self.current_idx = Some(ch[0]);
                self.rebuild_board_to(self.current_idx);
            }
        } else if let Some(r) = self.get_first_root() {
            self.current_idx = Some(r);
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 移动到第一个节点（主变体根节点）
    pub fn first(&mut self) {
        let root = self.get_first_root();
        self.current_idx = root;
        self.current_root = root;
        self.rebuild_board_to(self.current_idx);
    }

    /// 获取当前树根节点索引
    pub fn get_current_root(&self) -> Option<usize> {
        self.current_root
    }

    /// 移动到最后一个节点（主变体末端）
    pub fn last(&mut self) {
        let mut cur = self.current_idx.or_else(|| self.get_first_root());
        while let Some(c) = cur {
            let ch = self.tree.get_children(c);
            if ch.is_empty() {
                break;
            }
            cur = Some(ch[0]);
        }
        self.current_idx = cur;
        self.rebuild_board_to(self.current_idx);
    }

    /// 移动到指定节点（按索引）
    pub fn go_to_index(&mut self, idx: usize) {
        self.current_idx = Some(idx);
        if self.tree.get_roots().contains(&idx) {
            self.current_root = Some(idx);
        }
        self.rebuild_board_to(self.current_idx);
    }

    // ========================================================================
    // 树操作
    // ========================================================================

    /// 删除子树
    ///
    /// 删除指定节点及其所有后代。如果当前节点在删除的子树中，
    /// 则将当前位置移动到被删除节点的父节点。
    ///
    /// # 错误
    /// - `TreeError::InvalidRootChange`：不能删除根节点
    pub fn delete_subtree(&mut self, idx: usize) -> Result<(), crate::GoError> {
        if self.tree.get_roots().contains(&idx) {
            return Err(crate::TreeError::InvalidRootChange.into());
        }

        let parent = self.tree.get_parent(idx);
        self.tree.remove_subtree(idx)?;

        if let Some(p) = parent {
            self.current_idx = Some(p);
            if self.tree.get_roots().contains(&p) {
                self.current_root = Some(p);
            }
        } else {
            let root = self.get_first_root();
            self.current_idx = root;
            self.current_root = root;
        }
        self.rebuild_board_to(self.current_idx);

        Ok(())
    }

    /// 检查指定节点是否为根节点
    pub fn is_root(&self, idx: usize) -> bool {
        self.tree.get_roots().contains(&idx)
    }

    /// 设置根节点属性
    pub fn set_root_property(&mut self, prop: Property, values: Vec<String>) {
        if let Some(root) = self.get_current_root() {
            if let Some(node) = self.tree.get_node_mut(root) {
                node.set(prop, values);
            }
        }
    }

    /// 获取主变体路径上的所有节点索引（按顺序）
    pub fn mainline(&self) -> Vec<usize> {
        let mut res = Vec::new();
        let mut cur = self.get_current_root();
        while let Some(c) = cur {
            res.push(c);
            let ch = self.tree.get_children(c);
            if ch.is_empty() {
                break;
            }
            cur = Some(ch[0]);
        }
        res
    }

    /// 获取所有根节点索引
    pub fn get_roots(&self) -> &[usize] {
        self.tree.get_roots()
    }

    /// 切换到指定的根节点
    pub fn switch_to_root(&mut self, root_idx: usize) {
        if self.tree.get_roots().contains(&root_idx) {
            self.current_root = Some(root_idx);
            self.current_idx = Some(root_idx);
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 添加一个新的根节点
    ///
    /// 创建一个新的空树，初始化基本属性，并切换到该树
    ///
    /// # 参数
    /// - `size`: 棋盘大小
    /// - `rules`: 规则名称
    /// - `komi`: 贴目值
    /// - `handicap`: 让子数
    pub fn add_root(&mut self, size: u8, rules: &str, komi: &str, handicap: u8) {
        let mut root_data = HashMap::new();
        root_data.insert(Property::GM, vec!["1".to_string()]);
        root_data.insert(Property::FF, vec!["4".to_string()]);
        root_data.insert(Property::SZ, vec![size.to_string()]);
        root_data.insert(Property::RU, vec![rules.to_string()]);

        if handicap > 1 {
            let star_points = Self::get_handicap_points(handicap, size);
            let ab_values: Vec<String> = star_points
                .iter()
                .filter(|pt| pt.is_valid(size))
                .map(|pt| pt.to_sgf())
                .collect();
            root_data.insert(Property::HA, vec![handicap.to_string()]);
            root_data.insert(Property::AB, ab_values);
            root_data.insert(Property::KM, vec!["0.5".to_string()]);
            self.board = Self::setup_board(size, handicap);
        } else {
            root_data.insert(Property::KM, vec![komi.to_string()]);
            self.board = Board::new(size);
        }

        if let Ok(idx) = self.tree.add_node(None, root_data) {
            self.switch_to_root(idx);
        }
    }

    /// 获取当前节点的子节点着法列表（用于显示变体提示）
    ///
    /// 返回每个子节点的着法信息：(颜色, 位置)，pass 时位置为 None
    pub fn get_variation_moves(&self) -> Vec<(Color, Option<Point>)> {
        let mut moves = Vec::new();
        let parent = self.current_idx.or_else(|| self.get_first_root());

        if let Some(p) = parent {
            for &child in self.tree.get_children(p) {
                if let Some(node) = self.tree.get_node(child) {
                    if let Some(mv) = node.to_move(self.board.size) {
                        moves.push(mv);
                    }
                }
            }
        }
        moves
    }

    // ========================================================================
    // 棋盘状态管理
    // ========================================================================

    /// 重建棋盘到指定节点
    ///
    /// 重置棋盘为空，然后按顺序应用从根到目标节点的：
    /// 1. 设置属性（AB/AW/AE）
    /// 2. 着法（B/W）
    ///
    /// 这确保棋盘状态与 SGF 文件中的描述完全一致。
    pub fn rebuild_board_to(&mut self, idx: Option<usize>) {
        let size = self.board.size;
        self.board = Board::new(size);
        self.black_captures = 0;
        self.white_captures = 0;
        self.ko_point = None;

        if idx.is_none() {
            return;
        }

        // 构建从根到目标节点的路径
        let mut path = Vec::new();
        let mut cur = idx;
        while let Some(i) = cur {
            path.push(i);
            cur = self.tree.get_parent(i);
        }
        path.reverse();

        // 按顺序应用每个节点
        for &i in &path {
            if let Some(node) = self.tree.get_node(i) {
                apply_node_to_board(
                    node,
                    &mut self.board,
                    size,
                    &mut self.black_captures,
                    &mut self.white_captures,
                    &mut self.ko_point,
                );
            }
        }
        self.next_to_move = self.calculate_next_to_move();
    }

    // ========================================================================
    // 撤销/重做
    // ========================================================================

    /// 保存当前状态快照（用于撤销）
    fn push_snapshot(&mut self) {
        self.history.push((self.tree.clone(), self.current_idx));
        self.future.clear();
    }

    /// 撤销上一次操作
    ///
    /// 将当前状态保存到重做栈，然后恢复历史栈中的上一个状态。
    pub fn undo(&mut self) {
        if let Some((prev_tree, prev_idx)) = self.history.pop() {
            self.future.push((self.tree.clone(), self.current_idx));
            self.tree = prev_tree;
            self.current_idx = prev_idx;
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 重做上一次撤销的操作
    pub fn redo(&mut self) {
        if let Some((next_tree, next_idx)) = self.future.pop() {
            self.history.push((self.tree.clone(), self.current_idx));
            self.tree = next_tree;
            self.current_idx = next_idx;
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 检查是否可以撤销
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// 检查是否可以重做
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    // ========================================================================
    // 着法操作
    // ========================================================================

    /// 添加着法
    ///
    /// 检查着法合法性后添加到游戏树。
    /// - 如果该着法已存在（作为子节点），则导航到该分支
    /// - 否则创建新节点
    ///
    /// # 参数
    /// - `mv`：要添加的着法，包含颜色和位置
    ///
    /// # 错误
    /// - `IllegalMoveError`：着法不合法（如自杀、打劫）
    pub fn add_move(&mut self, mv: Move) -> Result<(), crate::GoError> {
        // 让子棋的特殊检查：第一步必须是白棋
        if self.get_handicap() > 1 {
            let move_count = self.count_moves_in_path();
            if move_count == 0 && mv.color != Color::White {
                return Err(crate::IllegalMoveError::InvalidMove.into());
            }
        }

        // 检查着法合法性
        self.board.is_legal(&mv, self.ko_point, false)?;

        // 确定要添加的属性（B 或 W）
        let prop = match mv.color {
            Color::Black => Property::B,
            Color::White => Property::W,
        };
        let pt_str = mv.point.map(|p| p.to_sgf()).unwrap_or_default();

        // 检查是否已存在相同着法的子节点
        let parent = self.current_idx.or_else(|| self.get_first_root());
        if let Some(p) = parent {
            for &child in self.tree.get_children(p) {
                if let Some(node) = self.tree.get_node(child) {
                    if let Some(v) = node.get(&prop) {
                        if v.first().map(|s| s.as_str()) == Some(&pt_str) {
                            self.current_idx = Some(child);
                            self.rebuild_board_to(self.current_idx);
                            return Ok(());
                        }
                    }
                }
            }
        }

        // 创建新节点
        self.push_snapshot();
        let (captured, ko) = self.board.apply_move_uncheck(&mv);

        match mv.color {
            Color::Black => self.black_captures += captured.len(),
            Color::White => self.white_captures += captured.len(),
        }
        self.ko_point = ko;

        let mut map = HashMap::new();
        map.insert(prop, vec![pt_str]);
        let parent = self.current_idx.or_else(|| self.get_first_root());
        let idx = self.tree.add_node(parent, map).unwrap();
        self.current_idx = Some(idx);
        self.next_to_move = self.calculate_next_to_move();

        Ok(())
    }

    /// 计算从根到当前位置路径中的着法数量
    fn count_moves_in_path(&self) -> usize {
        let mut count = 0usize;
        let mut n = self.current_idx;

        while let Some(i) = n {
            if let Some(node) = self.tree.get_node(i) {
                if node.contains(Property::B) || node.contains(Property::W) {
                    count += 1;
                }
            }
            n = self.tree.get_parent(i);
        }

        count
    }

    /// 获取下一步该谁走（从缓存字段返回）
    pub fn next_to_move(&self) -> Color {
        self.next_to_move
    }

    /// 计算下一步该谁走
    ///
    /// 考虑以下因素：
    /// - PL 属性：明确指定下一步该谁走
    /// - Handicap：让子棋白先行
    /// - 着法计数：交替下棋
    fn calculate_next_to_move(&self) -> Color {
        let mut move_count = 0usize;
        let mut last_pl: Option<Color> = None;

        // 检查节点是否包含着法或设置属性
        let has_move_or_setup = |node: &Node, is_root: bool| -> bool {
            if node.has_move() {
                return true;
            }
            // 根节点的设置属性不计入着法计数（handicap stones）
            if is_root {
                return false;
            }
            node.has_setup()
        };

        // 遍历从根到当前位置的路径
        if let Some(mut n) = self.current_idx {
            while let Some(p) = self.tree.get_parent(n) {
                if let Some(node) = self.tree.get_node(n) {
                    if has_move_or_setup(node, false) {
                        move_count += 1;
                    }
                    if let Some(pl) = node.get_first(&Property::PL) {
                        last_pl = Color::from_str(pl);
                    }
                }
                n = p;
            }
            if let Some(node) = self.tree.get_node(n) {
                if has_move_or_setup(node, true) {
                    move_count += 1;
                }
                if let Some(pl) = node.get_first(&Property::PL) {
                    last_pl = Color::from_str(pl);
                }
            }
        } else if let Some(root) = self.get_current_root() {
            if let Some(node) = self.tree.get_node(root) {
                if has_move_or_setup(node, true) {
                    move_count += 1;
                }
                if let Some(pl) = node.get_first(&Property::PL) {
                    last_pl = Color::from_str(pl);
                }
            }
        }

        // PL 属性优先
        if let Some(pl_color) = last_pl {
            return if move_count % 2 == 0 {
                pl_color.opposite()
            } else {
                pl_color
            };
        }

        // 根据 handicap 和着法计数确定
        if self.get_handicap() > 1 {
            // 让子棋：第一步白棋，之后交替
            if move_count == 0 {
                Color::White
            } else if move_count % 2 == 1 {
                Color::Black
            } else {
                Color::White
            }
        } else {
            // 分先棋：黑先白后
            if move_count % 2 == 0 {
                Color::Black
            } else {
                Color::White
            }
        }
    }

    // ========================================================================
    // 查询方法
    // ========================================================================

    /// 获取节点深度（根节点深度为 1）
    pub fn node_depth(&self, idx: usize) -> usize {
        let mut depth = 0;
        let mut cur = Some(idx);
        while let Some(i) = cur {
            cur = self.tree.get_parent(i);
            if cur.is_some() {
                depth += 1;
            }
        }
        depth
    }

    /// 获取当前节点的手数（包含 pass）
    pub fn current_move_number(&self) -> usize {
        let mut count = 0usize;
        let mut n = self.current_idx;

        while let Some(i) = n {
            if let Some(node) = self.tree.get_node(i) {
                if node.contains(Property::B) || node.contains(Property::W) {
                    count += 1;
                }
            }
            n = self.tree.get_parent(i);
        }

        count
    }

    /// 获取主变体总手数
    pub fn total_moves(&self) -> usize {
        self.mainline()
            .iter()
            .filter(|&&idx| {
                self.tree
                    .get_node(idx)
                    .map(|n| n.contains(Property::B) || n.contains(Property::W))
                    .unwrap_or(false)
            })
            .count()
    }

    /// 获取当前着法信息
    ///
    /// 返回 (颜色, 位置, 手数)，pass 时位置为 None
    pub fn get_current_move_info(&self) -> Option<(Color, Option<Point>, usize)> {
        let idx = self.current_idx?;
        let node = self.tree.get_node(idx)?;
        let move_number = self.current_move_number();

        if let Some(v) = node.get(&Property::B) {
            if let Some(s) = v.first() {
                let pt = if s.is_empty() {
                    None
                } else {
                    Point::from_sgf(s, self.board.size)
                };
                return Some((Color::Black, pt, move_number));
            }
        }
        if let Some(v) = node.get(&Property::W) {
            if let Some(s) = v.first() {
                let pt = if s.is_empty() {
                    None
                } else {
                    Point::from_sgf(s, self.board.size)
                };
                return Some((Color::White, pt, move_number));
            }
        }
        None
    }

    /// 获取主变体所有着法
    ///
    /// 返回每步的 (颜色, 位置, 手数)，pass 时位置为 None
    pub fn get_all_moves(&self) -> Vec<(Color, Option<Point>, usize)> {
        let mut moves = Vec::new();
        let mut move_number = 0usize;

        for idx in self.mainline() {
            if let Some(node) = self.tree.get_node(idx) {
                if let Some(v) = node.get(&Property::B) {
                    if let Some(s) = v.first() {
                        move_number += 1;
                        let pt = if s.is_empty() {
                            None
                        } else {
                            Point::from_sgf(s, self.board.size)
                        };
                        moves.push((Color::Black, pt, move_number));
                    }
                }
                if let Some(v) = node.get(&Property::W) {
                    if let Some(s) = v.first() {
                        move_number += 1;
                        let pt = if s.is_empty() {
                            None
                        } else {
                            Point::from_sgf(s, self.board.size)
                        };
                        moves.push((Color::White, pt, move_number));
                    }
                }
            }
        }
        moves
    }

    /// 获取从根到当前位置的所有着法
    ///
    /// 返回 (颜色, 位置, 手数)，pass 时位置为 None
    pub fn get_moves_to_current(&self) -> Vec<(Color, Option<Point>, usize)> {
        let mut moves = Vec::new();
        let mut move_number = 0usize;

        if let Some(cur) = self.current_idx {
            // 构建路径
            let mut path = Vec::new();
            let mut idx = cur;
            while let Some(parent) = self.tree.get_parent(idx) {
                path.push(idx);
                idx = parent;
            }
            path.push(idx);
            path.reverse();

            // 处理路径上的每个节点
            for &node_idx in &path {
                if let Some(node) = self.tree.get_node(node_idx) {
                    if let Some(v) = node.get(&Property::B) {
                        if let Some(s) = v.first() {
                            move_number += 1;
                            let pt = if s.is_empty() {
                                None
                            } else {
                                Point::from_sgf(s, self.board.size)
                            };
                            moves.push((Color::Black, pt, move_number));
                        }
                    }
                    if let Some(v) = node.get(&Property::W) {
                        if let Some(s) = v.first() {
                            move_number += 1;
                            let pt = if s.is_empty() {
                                None
                            } else {
                                Point::from_sgf(s, self.board.size)
                            };
                            moves.push((Color::White, pt, move_number));
                        }
                    }
                }
            }
        }
        moves
    }

    /// 获取指定节点的注释
    pub fn get_comment(&self, idx: usize) -> Option<String> {
        self.tree
            .get_node(idx)
            .and_then(|n| n.get(&Property::C).and_then(|v| v.first().cloned()))
    }

    /// 设置指定节点的注释
    pub fn set_comment(&mut self, idx: usize, comment: String) {
        self.push_snapshot();
        if let Some(node) = self.tree.get_node_mut(idx) {
            if comment.is_empty() {
                node.data.remove(&Property::C);
            } else {
                node.set(Property::C, vec![comment]);
            }
        }
    }

    // ========================================================================
    // 对局信息
    // ========================================================================

    /// 获取对局信息
    ///
    /// 从根节点收集所有元数据：
    /// - 棋手信息（PB/PW/BR/WR）
    /// - 赛事信息（EV/RO/PC）
    /// - 游戏参数（KM/RU/HA）
    /// - 日期和结果
    pub fn get_game_info(&self) -> GameInfo {
        let mut info = GameInfo::default();

        if let Some(root) = self.get_current_root() {
            let mut idx = root;
            while idx < self.tree.count_lived_nodes() {
                if let Some(node) = self.tree.get_node(idx) {
                    if info.komi.is_none() {
                        info.komi = node.get(&Property::KM).and_then(|v| v.first().cloned());
                    }
                    if info.rules.is_none() {
                        info.rules = node.get(&Property::RU).and_then(|v| v.first().cloned());
                    }
                    if info.black.is_none() {
                        info.black = node.get(&Property::PB).and_then(|v| v.first().cloned());
                    }
                    if info.white.is_none() {
                        info.white = node.get(&Property::PW).and_then(|v| v.first().cloned());
                    }
                    if info.black_rank.is_none() {
                        info.black_rank = node.get(&Property::BR).and_then(|v| v.first().cloned());
                    }
                    if info.white_rank.is_none() {
                        info.white_rank = node.get(&Property::WR).and_then(|v| v.first().cloned());
                    }
                    if info.event.is_none() {
                        info.event = node.get(&Property::EV).and_then(|v| v.first().cloned());
                    }
                    if info.round.is_none() {
                        info.round = node.get(&Property::RO).and_then(|v| v.first().cloned());
                    }
                    if info.place.is_none() {
                        info.place = node.get(&Property::PC).and_then(|v| v.first().cloned());
                    }
                    if info.date.is_none() {
                        info.date = node.get(&Property::DT).and_then(|v| v.first().cloned());
                    }
                    if info.result.is_none() {
                        info.result = node.get(&Property::RE).and_then(|v| v.first().cloned());
                    }
                    if info.game_name.is_none() {
                        info.game_name = node.get(&Property::GN).and_then(|v| v.first().cloned());
                    }
                    if info.handicap.is_none() {
                        info.handicap = node.get(&Property::HA).and_then(|v| v.first().cloned());
                    }
                    if info.black_team.is_none() {
                        info.black_team = node.get(&Property::BT).and_then(|v| v.first().cloned());
                    }
                    if info.white_team.is_none() {
                        info.white_team = node.get(&Property::WT).and_then(|v| v.first().cloned());
                    }
                    if info.user.is_none() {
                        info.user = node.get(&Property::US).and_then(|v| v.first().cloned());
                    }
                }

                if let Some(first_child) = self.tree.get_children(idx).first() {
                    idx = *first_child;
                } else {
                    break;
                }
            }
        }

        // 如果没有指定贴目，根据规则设置默认值
        if info.komi.is_none() || info.komi.as_deref() == Some("") {
            if let Some(ref rules) = info.rules {
                info.komi = Some(default_komi(rules).to_string());
            }
        }

        info
    }

    /// 设置对局信息
    pub fn set_game_info(&mut self, info: &GameInfo) {
        self.push_snapshot();
        if let Some(root) = self.get_current_root() {
            if let Some(node) = self.tree.get_node_mut(root) {
                set_info_field(node, Property::PB, &info.black);
                set_info_field(node, Property::PW, &info.white);
                set_info_field(node, Property::BR, &info.black_rank);
                set_info_field(node, Property::WR, &info.white_rank);
                set_info_field(node, Property::EV, &info.event);
                set_info_field(node, Property::RO, &info.round);
                set_info_field(node, Property::PC, &info.place);
                set_info_field(node, Property::DT, &info.date);
                set_info_field(node, Property::KM, &info.komi);
                set_info_field(node, Property::RE, &info.result);
                set_info_field(node, Property::GN, &info.game_name);
                set_info_field(node, Property::RU, &info.rules);
                set_info_field(node, Property::HA, &info.handicap);
                set_info_field(node, Property::BT, &info.black_team);
                set_info_field(node, Property::WT, &info.white_team);
                set_info_field(node, Property::US, &info.user);
            }
        }

        let handicap = info
            .handicap
            .as_ref()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0);
        if handicap > 1 {
            self.board = Self::setup_board(self.board.size, handicap);
        } else {
            self.board = Board::new(self.board.size);
            if let Some(root) = self.get_first_root() {
                if let Some(node) = self.tree.get_node_mut(root) {
                    node.data.remove(&Property::AB);
                }
            }
        }
        self.rebuild_board_to(self.current_idx);
    }

    // ========================================================================
    // SGF 文件操作
    // ========================================================================

    /// 加载 SGF 游戏树
    ///
    /// 替换当前游戏树，清空撤销历史，重建棋盘状态。
    /// 解析根节点获取棋盘大小和让子数。
    pub fn load_sgf(&mut self, tree: GameTree) {
        self.history.clear();
        self.future.clear();
        self.tree = tree;
        let root = self.tree.get_first_root();
        self.current_idx = root;
        self.current_root = root;

        if let Some(idx) = self.current_idx {
            if let Some(node) = self.tree.get_node(idx) {
                // 解析棋盘大小
                let size = node
                    .get_first(&Property::SZ)
                    .and_then(|s| {
                        let sz_val = s.split(':').next().unwrap_or(s);
                        sz_val.parse::<u8>().ok()
                    })
                    .unwrap_or(19);
                self.board = Board::new(size);

                self.black_captures = 0;
                self.white_captures = 0;
                self.ko_point = None;
            }
        }

        // 通过重建棋盘应用所有节点
        self.rebuild_board_to(self.current_idx);
        self.next_to_move = self.calculate_next_to_move();
    }

    /// 从文件加载 SGF
    pub fn load_from_file(&mut self, path: &Path) -> Result<(), crate::GoError> {
        let bytes = fs::read(path)?;
        let content = Self::decode_sgf_content(&bytes);
        let tree = parse(&content)?;
        self.load_sgf(tree);
        Ok(())
    }

    /// 保存到文件
    pub fn save_to_file(&self, path: &Path) -> Result<(), crate::GoError> {
        let s = crate::sgf::export(&self.tree)?;
        fs::write(path, s).map_err(Into::into)
    }

    /// 自动检测编码并解码 SGF 内容
    ///
    /// 优先尝试带 BOM 的编码，然后使用 chardetng 检测，
    /// 最后尝试常见的亚洲编码。
    fn decode_sgf_content(bytes: &[u8]) -> String {
        // 检查 UTF-16 BOM
        if bytes.starts_with(&[0xFF, 0xFE]) {
            let (decoded, _, had_errors) = encoding_rs::UTF_16LE.decode(bytes);
            if !had_errors {
                return decoded.into_owned();
            }
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            let (decoded, _, had_errors) = encoding_rs::UTF_16BE.decode(bytes);
            if !had_errors {
                return decoded.into_owned();
            }
        }

        // 使用 chardetng 检测编码
        let mut detector = EncodingDetector::new(Iso2022JpDetection::Allow);
        detector.feed(bytes, true);
        let detected_encoding = detector.guess(None, chardetng::Utf8Detection::Allow);
        let (result, had_errors) = detected_encoding.decode_with_bom_removal(bytes);

        if !had_errors && Self::is_valid_sgf_content(&result.to_string()) {
            return result.to_string();
        }

        // 尝试常见的亚洲编码
        let encodings_priority = [
            (encoding_rs::GBK, "GBK"),
            (encoding_rs::GB18030, "GB18030"),
            (encoding_rs::BIG5, "BIG5"),
            (encoding_rs::SHIFT_JIS, "SHIFT_JIS"),
            (encoding_rs::EUC_JP, "EUC-JP"),
            (encoding_rs::EUC_KR, "EUC-KR"),
            (encoding_rs::UTF_8, "UTF-8"),
        ];

        for (encoding, _) in encodings_priority {
            let (decoded, _, had_errors) = encoding.decode(bytes);
            if !had_errors && Self::is_valid_sgf_content(&decoded.to_string()) {
                return decoded.to_string();
            }
        }

        // 最后手段：忽略错误
        String::from_utf8_lossy(bytes).to_string()
    }

    /// 检查解码后的内容是否为有效的 SGF
    fn is_valid_sgf_content(s: &str) -> bool {
        !s.chars()
            .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    }

    // ========================================================================
    // 查找方法
    // ========================================================================

    /// 查找指定位置的最后一次着法
    ///
    /// 从后往前搜索，返回第一个在该位置的黑或白着法。
    pub fn find_move_at_point(&self, pt: Point) -> Option<usize> {
        let sgf_str = pt.to_sgf();
        for (i, node) in self.tree.get_nodes().iter().enumerate().rev() {
            if node.deleted {
                continue;
            }
            if let Some(v) = node.get(&Property::B) {
                if v.first().map(|s| s == &sgf_str).unwrap_or(false) {
                    return Some(i);
                }
            }
            if let Some(v) = node.get(&Property::W) {
                if v.first().map(|s| s == &sgf_str).unwrap_or(false) {
                    return Some(i);
                }
            }
        }
        None
    }

    /// 获取指定节点的详细信息
    pub fn get_node_info(&self, idx: usize) -> Option<NodeInfo> {
        self.tree.get_node(idx).map(|node| {
            let kind = if node.contains(Property::W) {
                2
            } else if node.contains(Property::B) {
                1
            } else {
                0
            };
            let comment = node.get(&Property::C).and_then(|v| v.first().cloned());
            NodeInfo {
                kind,
                comment,
                depth: self.node_depth(idx),
            }
        })
    }

    /// 获取所有节点的列表
    pub fn all_nodes(&self) -> Vec<(usize, NodeInfo)> {
        let current_root = self.current_root;
        self.tree
            .get_nodes()
            .iter()
            .enumerate()
            .filter_map(|(i, node)| {
                if node.deleted {
                    return None;
                }
                if let Some(root) = current_root {
                    if !self.is_node_in_tree(root, i) {
                        return None;
                    }
                }
                self.get_node_info(i).map(|info| (i, info))
            })
            .collect()
    }

    /// 检查节点 idx 是否在以 root 为根的树中
    fn is_node_in_tree(&self, root: usize, idx: usize) -> bool {
        let mut cur = Some(idx);
        while let Some(c) = cur {
            if c == root {
                return true;
            }
            cur = self.tree.get_parent(c);
        }
        false
    }

    /// 获取棋盘大小
    pub fn board_size(&self) -> u8 {
        self.board.size
    }

    // ========================================================================
    // 棋盘标记管理
    // ========================================================================

    /// 获取当前节点的标记
    pub fn get_marks(&self) -> HashMap<Point, StoneMark> {
        let mut marks = HashMap::new();
        let idx = match self.current_idx {
            Some(i) => i,
            None => return marks,
        };

        if let Some(node) = self.tree.get_node(idx) {
            // CR: Circle
            if let Some(cr_values) = node.get(&Property::CR) {
                for coord in cr_values {
                    if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                        marks.insert(pt, StoneMark::Circle);
                    }
                }
            }
            // TR: Triangle
            if let Some(tr_values) = node.get(&Property::TR) {
                for coord in tr_values {
                    if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                        marks.insert(pt, StoneMark::Triangle);
                    }
                }
            }
            // SQ: Square
            if let Some(sq_values) = node.get(&Property::SQ) {
                for coord in sq_values {
                    if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                        marks.insert(pt, StoneMark::Square);
                    }
                }
            }
            // MA: Mark / Cross
            if let Some(ma_values) = node.get(&Property::MA) {
                for coord in ma_values {
                    if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                        marks.insert(pt, StoneMark::XMark);
                    }
                }
            }
            // LB: Label
            if let Some(lb_values) = node.get(&Property::LB) {
                for coord in lb_values {
                    if let Some((sgf_coord, label)) = coord.split_once(':') {
                        if let Some(pt) = Point::from_sgf(sgf_coord, self.board.size) {
                            let letter_idx = if label.len() == 1 {
                                let c = label.chars().next().unwrap();
                                if c.is_ascii_uppercase() {
                                    c as usize - 'A' as usize
                                } else if c.is_ascii_lowercase() {
                                    c as usize - 'a' as usize + 26
                                } else {
                                    0
                                }
                            } else {
                                0
                            };
                            marks.insert(pt, StoneMark::Letter(letter_idx));
                        }
                    }
                }
            }
        }
        marks
    }

    /// 设置当前节点的标记
    pub fn set_mark(&mut self, pt: Point, mark: StoneMark) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            let sgf = pt.to_sgf();
            let props = [
                Property::CR,
                Property::TR,
                Property::SQ,
                Property::MA,
                Property::LB,
            ];

            // 先获取 Letter 需要的下一个字母（如果有的话）
            let lb_value = if matches!(mark, StoneMark::Letter(_)) {
                let next_letter = self.get_next_letter_index();
                Some(format!(
                    "{}:{}",
                    sgf,
                    Self::letter_index_to_char(next_letter)
                ))
            } else {
                None
            };

            if let Some(node) = self.tree.get_node_mut(idx) {
                for prop in &props {
                    if let Some(values) = node.data.get_mut(prop) {
                        values.retain(|v| !v.starts_with(&sgf));
                    }
                }
                // 添加新标记
                match mark {
                    StoneMark::Circle => {
                        node.add_value(Property::CR, sgf);
                    }
                    StoneMark::Triangle => {
                        node.add_value(Property::TR, sgf);
                    }
                    StoneMark::Square => {
                        node.add_value(Property::SQ, sgf);
                    }
                    StoneMark::XMark => {
                        node.add_value(Property::MA, sgf);
                    }
                    StoneMark::Letter(_) => {
                        if let Some(value) = lb_value {
                            node.add_value(Property::LB, value);
                        }
                    }
                }
            }
        }
    }

    /// 获取下一个可用的字母索引
    fn get_next_letter_index(&self) -> usize {
        let marks = self.get_marks();
        let mut used_indices: HashSet<usize> = HashSet::new();
        for mark in marks.values() {
            if let StoneMark::Letter(idx) = mark {
                used_indices.insert(*idx);
            }
        }
        for i in 0..52 {
            if !used_indices.contains(&i) {
                return i;
            }
        }
        0
    }

    /// 将字母索引转换为字符 (0-25 = A-Z, 26-51 = a-z)
    fn letter_index_to_char(idx: usize) -> char {
        if idx < 26 {
            (b'A' + idx as u8) as char
        } else {
            (b'a' + (idx - 26) as u8) as char
        }
    }

    /// 移除当前节点的指定标记
    pub fn remove_mark(&mut self, pt: Point) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            if let Some(node) = self.tree.get_node_mut(idx) {
                let sgf = pt.to_sgf();
                let props = [Property::CR, Property::TR, Property::SQ, Property::MA];
                for prop in &props {
                    if let Some(values) = node.data.get_mut(prop) {
                        values.retain(|v| v != &sgf);
                    }
                }
                if let Some(values) = node.data.get_mut(&Property::LB) {
                    values.retain(|v| !v.starts_with(&format!("{}:", sgf)));
                }
            }
        }
    }

    /// 清除当前节点的所有标记
    pub fn clear_marks(&mut self) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            if let Some(node) = self.tree.get_node_mut(idx) {
                node.data.remove(&Property::CR);
                node.data.remove(&Property::TR);
                node.data.remove(&Property::SQ);
                node.data.remove(&Property::MA);
                node.data.remove(&Property::LB);
            }
        }
    }

    // ========================================================================
    // 摆子管理
    // ========================================================================

    /// 在指定位置放置棋子（摆子）
    ///
    /// 摆子不受围棋规则限制，可以自由放置棋子
    /// 如果当前节点是 setup 节点，追加到该节点
    /// 否则创建新的摆子节点
    pub fn place_stone(&mut self, pt: Point, color: Color) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            if self.is_root(idx) {
                self.add_stone_to_node(idx, pt, color);
            } else if self.is_setup_node_idx(idx) {
                self.add_stone_to_node(idx, pt, color);
            } else {
                let new_idx = self.find_or_create_setup_node(idx, color);
                self.add_stone_to_node(new_idx, pt, color);
                self.current_idx = Some(new_idx);
            }
        }
        self.rebuild_board_to(self.current_idx);
    }

    fn is_setup_node_idx(&self, idx: usize) -> bool {
        if let Some(node) = self.tree.get_node(idx) {
            if node.contains(Property::B) || node.contains(Property::W) {
                return false;
            }
            node.contains(Property::AB)
                || node.contains(Property::AW)
                || node.contains(Property::AE)
                || node.contains(Property::PL)
        } else {
            false
        }
    }

    fn find_or_create_setup_node(&mut self, parent_idx: usize, color: Color) -> usize {
        if let Some(child_idx) = self.tree.get_children(parent_idx).first().copied() {
            if let Some(node) = self.tree.get_node(child_idx) {
                if Self::is_setup_node(node) {
                    return child_idx;
                }
            }
        }

        let mut map = std::collections::HashMap::new();
        map.insert(
            Property::PL,
            vec![if color == Color::Black {
                "B".to_string()
            } else {
                "W".to_string()
            }],
        );
        self.tree.add_node(Some(parent_idx), map).unwrap()
    }

    fn is_setup_node(node: &Node) -> bool {
        if node.contains(Property::B) || node.contains(Property::W) {
            return false;
        }
        node.contains(Property::AB)
            || node.contains(Property::AW)
            || node.contains(Property::AE)
            || node.contains(Property::PL)
    }

    fn add_stone_to_node(&mut self, node_idx: usize, pt: Point, color: Color) {
        if let Some(node) = self.tree.get_node_mut(node_idx) {
            let sgf = pt.to_sgf();
            let prop = if color == Color::Black {
                Property::AB
            } else {
                Property::AW
            };
            if let Some(values) = node.data.get_mut(&prop) {
                if !values.contains(&sgf) {
                    values.push(sgf.clone());
                }
            } else {
                node.add_value(prop, sgf.clone());
            }
            let other_prop = if color == Color::Black {
                Property::AW
            } else {
                Property::AB
            };
            if let Some(values) = node.data.get_mut(&other_prop) {
                values.retain(|v| v != &sgf);
            }
            if let Some(values) = node.data.get_mut(&Property::AE) {
                values.retain(|v| v != &sgf);
            }
        }
    }

    /// 获取当前局面的棋子位置
    ///
    /// 从根节点到当前节点，累积所有 AB/AW/AE 属性
    pub fn get_stones(&self) -> HashMap<Point, Color> {
        let mut stones = HashMap::new();
        let idx = match self.current_idx {
            Some(i) => i,
            None => return stones,
        };

        let mut path = Vec::new();
        let mut cur = Some(idx);
        while let Some(i) = cur {
            path.push(i);
            cur = self.tree.get_parent(i);
        }
        path.reverse();

        for &i in &path {
            if let Some(node) = self.tree.get_node(i) {
                if let Some(ab_values) = node.get(&Property::AB) {
                    for coord in ab_values {
                        if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                            stones.insert(pt, Color::Black);
                        }
                    }
                }
                if let Some(aw_values) = node.get(&Property::AW) {
                    for coord in aw_values {
                        if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                            stones.insert(pt, Color::White);
                        }
                    }
                }
                if let Some(ae_values) = node.get(&Property::AE) {
                    for coord in ae_values {
                        if let Some(pt) = Point::from_sgf(coord, self.board.size) {
                            stones.remove(&pt);
                        }
                    }
                }
            }
        }
        stones
    }

    /// 移除指定位置的摆子（使用 AE 属性）
    pub fn remove_stone(&mut self, pt: Point) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            if self.is_root(idx) {
                if let Some(node) = self.tree.get_node_mut(idx) {
                    let sgf = pt.to_sgf();
                    if let Some(values) = node.data.get_mut(&Property::AB) {
                        values.retain(|v| v != &sgf);
                    }
                    if let Some(values) = node.data.get_mut(&Property::AW) {
                        values.retain(|v| v != &sgf);
                    }
                    node.add_value(Property::AE, sgf);
                }
            } else if self.is_setup_node_idx(idx) {
                if let Some(node) = self.tree.get_node_mut(idx) {
                    node.add_value(Property::AE, pt.to_sgf());
                }
            } else {
                let new_idx = self.find_or_create_setup_node(idx, Color::White);
                if let Some(node) = self.tree.get_node_mut(new_idx) {
                    node.add_value(Property::AE, pt.to_sgf());
                }
                self.current_idx = Some(new_idx);
            }
        }
        self.rebuild_board_to(self.current_idx);
    }

    /// 清除所有摆子
    pub fn clear_stones(&mut self) {
        self.push_snapshot();
        if let Some(idx) = self.current_idx {
            if let Some(node) = self.tree.get_node_mut(idx) {
                node.data.remove(&Property::AB);
                node.data.remove(&Property::AW);
                node.data.remove(&Property::AE);
            }
        }
        self.rebuild_board_to(self.current_idx);
    }
}

// ============================================================================
// 辅助函数
// ============================================================================

/// 将节点属性应用到棋盘
///
/// 处理顺序：
/// 1. AB - 添加黑子
/// 2. AW - 添加白子
/// 3. AE - 移除棋子
/// 4. B - 黑棋着法
/// 5. W - 白棋着法
fn apply_node_to_board(
    node: &Node,
    board: &mut Board,
    size: u8,
    black_captures: &mut usize,
    white_captures: &mut usize,
    ko_point: &mut Option<Point>,
) {
    // AB：添加黑子
    if let Some(ab_values) = node.get(&Property::AB) {
        for sgf_coord in ab_values {
            if let Some(pt) = Point::from_sgf(sgf_coord, size) {
                if pt.is_valid(size) {
                    board.set(pt, Color::Black);
                }
            }
        }
    }

    // AW：添加白子
    if let Some(aw_values) = node.get(&Property::AW) {
        for sgf_coord in aw_values {
            if let Some(pt) = Point::from_sgf(sgf_coord, size) {
                if pt.is_valid(size) {
                    board.set(pt, Color::White);
                }
            }
        }
    }

    // AE：移除棋子
    if let Some(ae_values) = node.get(&Property::AE) {
        for sgf_coord in ae_values {
            if let Some(pt) = Point::from_sgf(sgf_coord, size) {
                if pt.is_valid(size) {
                    board.remove(pt);
                }
            }
        }
    }

    // B：黑棋着法
    if let Some(v) = node.get(&Property::B) {
        if let Some(s) = v.first() {
            if let Some(mv) = Move::form_sgf_val(s, Color::Black, size) {
                let (captured, ko) = board.apply_move_uncheck(&mv);
                *black_captures += captured.len();
                *ko_point = ko;
            }
        }
    }

    // W：白棋着法
    if let Some(v) = node.get(&Property::W) {
        if let Some(s) = v.first() {
            if let Some(mv) = Move::form_sgf_val(s, Color::White, size) {
                let (captured, ko) = board.apply_move_uncheck(&mv);
                *white_captures += captured.len();
                *ko_point = ko;
            }
        }
    }
}

/// 设置或删除节点属性
///
/// - `Some("")`：删除属性
/// - `Some(value)`：设置属性值
/// - `None`：删除属性
fn set_info_field(node: &mut Node, prop: Property, value: &Option<String>) {
    match value {
        Some(v) if !v.is_empty() => {
            node.set(prop, vec![v.clone()]);
        }
        _ => {
            node.data.remove(&prop);
        }
    }
}

/// 根据规则获取默认贴目值
pub fn default_komi(rules: &str) -> &'static str {
    match rules.to_lowercase().as_str() {
        "japanese" => "6.5",
        "chinese" => "7.5",
        "aga" => "7.0",
        "new zealand" => "6.5",
        _ => "6.5",
    }
}

// ============================================================================
// 数据结构
// ============================================================================

/// 节点信息
#[derive(Debug, Clone)]
pub struct NodeInfo {
    /// 节点类型：0=无着法，1=黑，2=白
    pub kind: u8,
    /// 注释内容
    pub comment: Option<String>,
    /// 节点深度
    pub depth: usize,
}

/// 对局信息
#[derive(Debug, Clone, Default)]
pub struct GameInfo {
    /// 黑方棋手
    pub black: Option<String>,
    /// 白方棋手
    pub white: Option<String>,
    /// 黑方段位
    pub black_rank: Option<String>,
    /// 白方段位
    pub white_rank: Option<String>,
    /// 赛事名称
    pub event: Option<String>,
    /// 轮次
    pub round: Option<String>,
    /// 对局地点
    pub place: Option<String>,
    /// 对局日期
    pub date: Option<String>,
    /// 贴目
    pub komi: Option<String>,
    /// 对局结果
    pub result: Option<String>,
    /// 棋谱名称
    pub game_name: Option<String>,
    /// 规则
    pub rules: Option<String>,
    /// 让子数
    pub handicap: Option<String>,
    /// 黑方队伍
    pub black_team: Option<String>,
    /// 白方队伍
    pub white_team: Option<String>,
    /// 录入者
    pub user: Option<String>,
}

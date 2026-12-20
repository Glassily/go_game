//! # Record - 对局记录模块
//!
//! 提供完整的围棋对局管理功能。
//!
//! # 核心功能
//! - **着法管理**：添加着法、自动合法性检查
//! - **撤销重做**：完整的撤销/重做历史记录
//! - **棋盘状态**：根据游戏树自动重建当前局面
//! - **让子棋**：支持 2-5 子让子棋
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
use std::io::Write;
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

/// 可撤销操作保存的完整位置状态。
///
/// 棋盘、提子数和劫点可以由树与当前节点重新推导，但当前根必须随快照
/// 一起保存，否则跨树撤销后节点和根会失配。
#[derive(Clone)]
struct RecordSnapshot {
    tree: GameTree,
    current_idx: Option<usize>,
    current_root: Option<usize>,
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
    /// 撤销历史栈
    history: Vec<RecordSnapshot>,
    /// 重做历史栈
    future: Vec<RecordSnapshot>,
    /// 当前劫点位置（用于防止即时劫）
    ko_point: Option<Point>,
    /// 当前下一步该谁走
    next_to_move: Color,
    /// 自上次载入或成功保存以来，文档内容是否发生变化
    modified: bool,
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

        Self {
            tree: GameTree::new(),
            current_idx: None,
            current_root: None,
            board: Board::new(size),
            black_captures: 0,
            white_captures: 0,
            history: Vec::new(),
            future: Vec::new(),
            ko_point: None,
            next_to_move: Color::Black,
            modified: true,
        }
        .with_initial_root(root_data)
    }

    fn with_initial_root(mut self, root_data: HashMap<Property, Vec<String>>) -> Self {
        self.tree = GameTree::from(root_data);
        let root = self.tree.get_first_root();
        self.current_idx = root;
        self.current_root = root;
        self
    }

    /// 获取第一个根节点索引
    fn get_first_root(&self) -> Option<usize> {
        self.tree.get_roots().first().copied()
    }

    /// 查找节点所属且仍存活的主树根。
    fn node_root(&self, idx: usize) -> Option<usize> {
        let node = self.tree.get_node(idx)?;
        if node.deleted {
            return None;
        }
        let mut cur = idx;
        while let Some(parent) = self.tree.get_parent(cur) {
            cur = parent;
        }
        self.is_root(cur).then_some(cur)
    }

    /// 解析某个根声明的方形棋盘尺寸；无法使用时返回 `None`。
    fn root_board_size(&self, root_idx: usize) -> Option<u8> {
        let raw = self.tree.get_node(root_idx)?.get_first(&Property::SZ)?;
        let size = raw.split(':').next().unwrap_or(raw);
        size.parse::<u8>()
            .ok()
            .filter(|size| (2..=25).contains(size))
    }

    /// 当前树是否有任何着法节点。
    fn current_tree_has_moves(&self) -> bool {
        let Some(root) = self.get_current_root() else {
            return false;
        };
        self.tree
            .get_nodes()
            .iter()
            .enumerate()
            .any(|(idx, node)| !node.deleted && node.has_move() && self.is_node_in_tree(root, idx))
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
            if let Some(root) = self.get_current_root() {
                let ab_values: Vec<String> = Self::get_handicap_points(handicap, size)
                    .iter()
                    .filter(|pt| pt.is_valid(size))
                    .map(|pt| pt.to_sgf())
                    .collect();
                self.set_root_property_for(root, Property::HA, vec![handicap.to_string()]);
                self.set_root_property_for(root, Property::AB, ab_values);
                self.set_root_property_for(root, Property::KM, vec!["0.5".to_string()]);
            }
        } else {
            if let Some(root) = self.get_current_root() {
                if let Some(node) = self.tree.get_node_mut(root) {
                    node.data.remove(&Property::HA);
                    node.data.remove(&Property::AB);
                }
            }
        }

        // 从树重建棋盘、提子数和行棋方。
        if self.current_idx.is_some() {
            self.rebuild_board_to(self.current_idx);
        } else {
            self.board = Board::new(size);
            self.next_to_move = self.calculate_next_to_move();
        }
        self.modified = true;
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
            self.current_idx = self.tree.get_parent(c);
            self.rebuild_board_to(self.current_idx);
        }
    }

    /// 移动到下一个节点（主变体分支）
    pub fn next(&mut self) {
        if let Some(c) = self.current_idx {
            if let Some(&child) = self.tree.get_children(c).first() {
                self.current_idx = Some(child);
                self.rebuild_board_to(self.current_idx);
            }
        } else if let Some(r) = self.get_current_root().or_else(|| self.get_first_root()) {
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
        let mut cur = self
            .current_idx
            .or(self.get_current_root())
            .or_else(|| self.get_first_root());
        while let Some(c) = cur {
            let Some(&child) = self.tree.get_children(c).first() else {
                break;
            };
            cur = Some(child);
        }
        self.current_idx = cur;
        self.rebuild_board_to(self.current_idx);
    }

    /// 移动到指定节点（按索引）
    pub fn go_to_index(&mut self, idx: usize) {
        if let Some(root) = self.node_root(idx) {
            self.current_root = Some(root);
            self.current_idx = Some(idx);
            self.rebuild_board_to(self.current_idx);
        }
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
        if self.is_root(idx) {
            return Err(crate::TreeError::InvalidRootChange.into());
        }
        if self
            .tree
            .get_node(idx)
            .map(|node| node.deleted)
            .unwrap_or(true)
        {
            return Err(crate::TreeError::InvalidIndex(idx).into());
        }

        let parent = self.tree.get_parent(idx);
        let mut near = self.current_idx;
        let mut current_in_subtree = false;
        while let Some(node_idx) = near {
            if node_idx == idx {
                current_in_subtree = true;
                break;
            }
            near = self.tree.get_parent(node_idx);
        }

        self.push_snapshot();
        self.tree.remove_subtree(idx)?;
        if current_in_subtree {
            self.current_idx = parent;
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
                self.modified = true;
            }
        }
    }

    fn set_root_property_for(&mut self, root: usize, prop: Property, values: Vec<String>) {
        if let Some(node) = self.tree.get_node_mut(root) {
            node.set(prop, values);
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
        if self.is_root(root_idx) && self.tree.get_node(root_idx).is_some() {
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
        assert!((2..=25).contains(&size), "Board size must be 2-25");
        let mut root_data = HashMap::new();
        root_data.insert(Property::GM, vec!["1".to_string()]);
        root_data.insert(Property::FF, vec!["4".to_string()]);
        root_data.insert(Property::SZ, vec![size.to_string()]);
        root_data.insert(Property::RU, vec![rules.to_string()]);
        root_data.insert(Property::KM, vec![komi.to_string()]);

        if handicap > 1 {
            let star_points = Self::get_handicap_points(handicap, size);
            let ab_values: Vec<String> = star_points
                .iter()
                .filter(|pt| pt.is_valid(size))
                .map(|pt| pt.to_sgf())
                .collect();
            root_data.insert(Property::HA, vec![handicap.to_string()]);
            root_data.insert(Property::AB, ab_values);
        }

        self.push_snapshot();
        if let Ok(idx) = self.tree.add_node(None, root_data) {
            self.switch_to_root(idx);
        }
    }

    /// 获取当前节点的子节点着法列表（用于显示变体提示）
    ///
    /// 返回每个子节点的着法信息：(颜色, 位置)，pass 时位置为 None
    pub fn get_variation_moves(&self) -> Vec<(Color, Option<Point>)> {
        let mut moves = Vec::new();
        let parent = self
            .current_idx
            .or(self.get_current_root())
            .or_else(|| self.get_first_root());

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
        let idx = idx.filter(|&i| self.node_root(i).is_some());
        if let Some(i) = idx {
            self.current_root = self.node_root(i);
        }
        if self
            .current_root
            .map(|root| !self.is_root(root))
            .unwrap_or(true)
        {
            self.current_root = self.get_first_root();
        }
        let size = self
            .current_root
            .and_then(|root| self.root_board_size(root))
            .unwrap_or(19);
        self.current_idx = idx;
        self.board = Board::new(size);
        self.black_captures = 0;
        self.white_captures = 0;
        self.ko_point = None;

        if idx.is_none() {
            self.next_to_move = Color::Black;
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

    fn snapshot(&self) -> RecordSnapshot {
        RecordSnapshot {
            tree: self.tree.clone(),
            current_idx: self.current_idx,
            current_root: self.current_root,
        }
    }

    fn restore_snapshot(&mut self, snapshot: RecordSnapshot) {
        self.tree = snapshot.tree;
        self.current_idx = snapshot.current_idx;
        self.current_root = snapshot.current_root;
        self.rebuild_board_to(self.current_idx);
    }

    /// 保存当前状态快照（用于撤销）
    fn push_snapshot(&mut self) {
        let snapshot = self.snapshot();
        self.history.push(snapshot);
        self.future.clear();
        self.modified = true;
    }

    /// 撤销上一次操作
    ///
    /// 将当前状态保存到重做栈，然后恢复历史栈中的上一个状态。
    pub fn undo(&mut self) {
        if let Some(previous) = self.history.pop() {
            let current = self.snapshot();
            self.future.push(current);
            self.restore_snapshot(previous);
            self.modified = true;
        }
    }

    /// 重做上一次撤销的操作
    pub fn redo(&mut self) {
        if let Some(next) = self.future.pop() {
            let current = self.snapshot();
            self.history.push(current);
            self.restore_snapshot(next);
            self.modified = true;
        }
    }

    /// 当前树与其标记保存完后，清空「未保存」状态。
    pub fn mark_saved(&mut self) {
        self.modified = false;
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
        // 让子棋第一步默认由白棋下；显式 PL 可以覆盖默认先手方。
        if self.get_handicap() > 1
            && self.current_move_number() == 0
            && mv.color != self.next_to_move
        {
            return Err(crate::IllegalMoveError::InvalidMove.into());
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
        let parent = self
            .current_idx
            .or(self.get_current_root())
            .or_else(|| self.get_first_root());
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
        let parent = self
            .current_idx
            .or(self.get_current_root())
            .or_else(|| self.get_first_root());
        let idx = self.tree.add_node(parent, map).unwrap();
        self.current_idx = Some(idx);
        self.next_to_move = self.calculate_next_to_move();

        Ok(())
    }

    /// 获取下一步该谁走（从缓存字段返回）
    pub fn next_to_move(&self) -> Color {
        self.next_to_move
    }

    /// 是否存在尚未保存的文档修改；纯导航和浏览不会修改此状态。
    pub fn is_modified(&self) -> bool {
        self.modified
    }

    /// 计算下一步该谁走
    ///
    /// 考虑以下因素：
    /// - 根节点的 Handicap：让子棋默认白先行
    /// - 从根到当前节点的路径上最近一次 PL：显式指定先手方
    /// - 实际着法的颜色：一次着法（包括 Pass）后轮到对方
    ///
    /// 摆放棋子（AB/AW/AE）本身不会交换行棋方。
    fn calculate_next_to_move(&self) -> Color {
        let Some(root) = self.get_current_root() else {
            return Color::Black;
        };
        let Some(mut current) = self.current_idx else {
            // 根节点之前没有应用任何摆子或 PL。
            return Color::Black;
        };
        let mut path = Vec::new();
        loop {
            path.push(current);
            if current == root {
                break;
            }
            let Some(parent) = self.tree.get_parent(current) else {
                break;
            };
            current = parent;
        }
        if path.last().copied() != Some(root) {
            return Color::Black;
        }
        path.reverse();

        let mut next = if self.get_handicap() > 1 {
            Color::White
        } else {
            Color::Black
        };
        for idx in path {
            if let Some(node) = self.tree.get_node(idx) {
                // PL 声明的是该节点处应由谁行棋，先于本节点自己的着法生效。
                if let Some(color) = node
                    .get_first(&Property::PL)
                    .and_then(|value| Color::from_str(value))
                {
                    next = color;
                }
                if let Some(color) = node.color() {
                    next = color.opposite();
                }
            }
        }
        next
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
            let mut next_idx = Some(root);
            while let Some(idx) = next_idx {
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

                next_idx = self.tree.get_children(idx).first().copied();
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

    /// 设置当前树的棋谱信息。
    ///
    /// 普通信息字段只写入当前根。只有让子数发生变化时才同步初始摆子：
    /// - 棋盘还没有着法时，用标准让子点替换根节点的 `AB`；
    /// - 已有让子摆子但 `HA` 标注错误时，只要摆子已经与新标注一致，就只修正标注；
    /// - 已有对局着法且摆子与新标注不一致时拒绝修改，避免悄悄改变棋局初始局面。
    ///
    /// 失败时不修改树、棋盘或撤销历史。
    pub fn set_game_info(&mut self, info: &GameInfo) -> Result<(), crate::GoError> {
        let requested_handicap = match info.handicap.as_deref().map(str::trim) {
            None | Some("") => 0u8,
            Some(raw) => raw
                .parse::<u8>()
                .map_err(|_| crate::GoError::Other(format!("invalid handicap value: {}", raw)))?,
        };
        let Some(root) = self.get_current_root().filter(|&root| {
            self.tree
                .get_node(root)
                .map(|n| !n.deleted)
                .unwrap_or(false)
        }) else {
            return Err(crate::GoError::Other("no current game tree".to_string()));
        };

        let old_handicap = self.get_handicap();
        let size = self.root_board_size(root).unwrap_or(19);
        let desired_ab: Vec<String> = if requested_handicap > 1 {
            Self::get_handicap_points(requested_handicap, size)
                .into_iter()
                .filter(|pt| pt.is_valid(size))
                .map(|pt| pt.to_sgf())
                .collect()
        } else {
            Vec::new()
        };
        let setup_matches = {
            let Some(node) = self.tree.get_node(root) else {
                return Err(crate::GoError::Other("no current game tree".to_string()));
            };
            let actual: HashSet<&str> = node
                .get(&Property::AB)
                .map(|values| values.iter().map(String::as_str).collect())
                .unwrap_or_default();
            let expected: HashSet<&str> = desired_ab.iter().map(String::as_str).collect();
            actual == expected
        };

        let reset_setup = old_handicap != requested_handicap && !setup_matches;
        if reset_setup {
            if requested_handicap > 5 {
                return Err(crate::GoError::Other(format!(
                    "handicap {} is not supported; use 0-5",
                    requested_handicap
                )));
            }
            if self.current_tree_has_moves() {
                return Err(crate::GoError::Other(
                    "handicap can only be changed before the first move, or when the existing setup already matches"
                        .to_string(),
                ));
            }
        }

        self.push_snapshot();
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

            if reset_setup {
                if desired_ab.is_empty() {
                    node.data.remove(&Property::AB);
                } else {
                    node.set(Property::AB, desired_ab.clone());
                    // 摆成黑子的点不能再同时位于 AW 或 AE 中。
                    let added: HashSet<&str> = desired_ab.iter().map(String::as_str).collect();
                    if let Some(values) = node.data.get_mut(&Property::AW) {
                        values.retain(|value| !added.contains(value.as_str()));
                    }
                    if let Some(values) = node.data.get_mut(&Property::AE) {
                        values.retain(|value| !added.contains(value.as_str()));
                    }
                }
            }
        }

        self.rebuild_board_to(self.current_idx);
        Ok(())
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
        self.modified = false;

        // 通过重建棋盘应用所有节点
        self.rebuild_board_to(self.current_idx);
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
        let sgf = crate::sgf::export(&self.tree)?;
        let target = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()?.join(path)
        };
        let parent = target
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .ok_or_else(|| {
                crate::GoError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "target path has no parent directory",
                ))
            })?;
        let mut temp = tempfile::Builder::new()
            .prefix(".go_game-")
            .suffix(".sgf.tmp")
            .tempfile_in(parent)?;
        temp.write_all(sgf.as_bytes())?;
        temp.as_file().sync_all()?;

        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
            use windows_sys::Win32::Storage::FileSystem::{
                MOVEFILE_WRITE_THROUGH, MoveFileExW, ReplaceFileW,
            };
            // ReplaceFileW cannot replace a file while this process still has the
            // temporary file open. Keep TempPath for cleanup, but close the handle first.
            let mut temp_guard = temp.into_temp_path();
            let wide = |value: &std::ffi::OsStr| -> Vec<u16> {
                value.encode_wide().chain(Some(0)).collect()
            };
            let temp_path = wide(temp_guard.as_os_str());
            let target_path = wide(target.as_os_str());
            // SAFETY: both pointers are NUL-terminated UTF-16 buffers that outlive the calls.
            let replaced = unsafe {
                ReplaceFileW(
                    target_path.as_ptr(),
                    temp_path.as_ptr(),
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            };
            if replaced == 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_FILE_NOT_FOUND as i32) {
                    // On failure Drop removes the still-present temporary file.
                    return Err(error.into());
                }
                // SAFETY: pointers are NUL-terminated and remain valid for the whole call.
                let moved = unsafe {
                    MoveFileExW(
                        temp_path.as_ptr(),
                        target_path.as_ptr(),
                        MOVEFILE_WRITE_THROUGH,
                    )
                };
                if moved == 0 {
                    return Err(std::io::Error::last_os_error().into());
                }
            }
            // The original temporary path no longer exists. Disable cleanup before closing
            // the handle so Drop never attempts to delete the freshly replaced target.
            temp_guard.disable_cleanup(true);
            drop(temp_guard);
        }

        #[cfg(not(windows))]
        {
            temp.persist(&target)
                .map_err(|error| crate::GoError::Io(error.error))?;
        }
        Ok(())
    }

    /// 写入整个 SGF 集合到一个新文件；目标文件已存在时不会覆盖。
    pub fn write_new_file(&self, path: &Path) -> Result<(), crate::GoError> {
        let sgf = crate::sgf::export(&self.tree)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(sgf.as_bytes())?;
        file.sync_all()?;
        Ok(())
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
    /// 从后往前搜索当前树，返回第一个在该位置的黑或白着法。
    pub fn find_move_at_point(&self, pt: Point) -> Option<usize> {
        let sgf_str = pt.to_sgf();
        let current_root = self.get_current_root();
        for (i, node) in self.tree.get_nodes().iter().enumerate().rev() {
            if node.deleted {
                continue;
            }
            if let Some(root) = current_root {
                if !self.is_node_in_tree(root, i) {
                    continue;
                }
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

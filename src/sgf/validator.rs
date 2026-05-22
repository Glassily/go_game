use crate::model::{Color as ModelColor, Point};
use crate::sgf::property::Property;
use crate::sgf::tree::GameTree;
use crate::{Board, IllegalMoveError, Move};
use std::collections::HashSet;

/// SGF 验证错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum ValidationError {
    /// 无效的棋盘大小
    InvalidBoardSize { value: String, node_idx: usize },
    /// 坐标超出边界
    CoordinateOutOfBounds {
        coord: String,
        board_size: u8,
        node_idx: usize,
    },
    /// 位置已被占用
    PointOccupied { coord: String, node_idx: usize },
    /// 落子顺序错误
    TurnOrderViolation {
        expected: ModelColor,
        actual: ModelColor,
        node_idx: usize,
    },
    /// 让子棋局第一步必须为白棋
    HandicapFirstMoveMustBeWhite { node_idx: usize },
    /// 连续两个 Pass 但没有对局结果
    DoublePassWithoutResult { node_idx: usize },
    /// 无效的属性值
    InvalidPropertyValue {
        prop: String,
        value: String,
        node_idx: usize,
    },
    /// 缺少必需属性
    MissingRequiredProperty { prop: String, node_idx: usize },
    /// 非标准棋盘大小（警告）
    NonStandardBoardSize { value: u8, node_idx: usize },
    /// 未知属性（警告）
    UnknownProperty { prop: String, node_idx: usize },
    /// 重复属性（警告）
    DuplicateProperty { prop: String, node_idx: usize },
    /// 摆子覆盖了已有棋子
    SetupOverwritesStone { coord: String, node_idx: usize },
    /// 空游戏树
    EmptyTree,
    /// 无效的节点引用
    InvalidNodeReference { index: usize, context: String },
    /// 设置属性与落子属性混用
    ///
    /// SGF 标准规定 AB/AW/AE 不能与 B/W 在同一节点中混用
    SetupAndMoveMixed { node_idx: usize },
    /// 根节点缺少必需属性（严格模式警告）
    RootMissingProperty { prop: String, node_idx: usize },
    /// 根节点包含落子属性（严格模式警告）
    RootContainsMove { node_idx: usize },
}

/// 验证结果结构
#[derive(Debug, Default)]
pub struct ValidationResult {
    /// 错误列表（导致验证失败）
    pub errors: Vec<ValidationError>,
    /// 警告列表（不影响验证通过）
    pub warnings: Vec<ValidationError>,
}

impl ValidationResult {
    /// 判断验证是否通过
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// 判断是否有警告
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
}

/// SGF 格式验证器
pub struct SgfValidator {
    /// 是否启用严格模式
    strict: bool,
}

impl SgfValidator {
    /// 创建新的验证器
    pub fn new() -> Self {
        Self { strict: false }
    }

    /// 启用严格模式
    ///
    /// 严格模式下，未知属性将被报告为警告
    pub fn strict(mut self) -> Self {
        self.strict = true;
        self
    }

    /// 验证游戏树
    ///
    /// 检查棋盘大小、着法顺序、劫规则等
    pub fn validate(&self, tree: &GameTree) -> ValidationResult {
        let mut result = ValidationResult::default();
        let root_idx = match tree.get_root() {
            Some(idx) => idx,
            None => {
                result.errors.push(ValidationError::EmptyTree);
                return result;
            }
        };

        if self.strict {
            self.validate_root_strict(tree, root_idx, &mut result);
        }

        let (board_size, handicap) = match self.parse_root_metadata(tree, root_idx, &mut result) {
            Ok(v) => v,
            Err(_) => return result,
        };

        let initial_board = Board::new(board_size);
        let (board, setup_errors) = self.apply_setup(
            &initial_board,
            tree.get_node(root_idx).unwrap(),
            board_size,
            root_idx,
        );
        result.errors.extend(setup_errors);

        let mut initial_next_turn = ModelColor::Black;
        if let Some(node) = tree.get_node(root_idx) {
            if handicap > 1 {
                initial_next_turn = ModelColor::White;
            }
            if let Some(pl) = node.get_first(Property::PL) {
                if pl == "W" {
                    initial_next_turn = ModelColor::White;
                } else if pl == "B" {
                    initial_next_turn = ModelColor::Black;
                }
            }
        }

        self.validate_node(
            tree,
            root_idx,
            &board,
            true,
            board_size,
            handicap,
            initial_next_turn,
            None,
            false,
            &mut result,
        );
        result
    }

    /// 严格模式下验证根节点
    ///
    /// 检查：
    /// - 是否包含必需属性 FF、SZ
    /// - 是否不包含落子属性 B/W
    fn validate_root_strict(
        &self,
        tree: &GameTree,
        root_idx: usize,
        result: &mut ValidationResult,
    ) {
        let node = match tree.get_node(root_idx) {
            Some(n) => n,
            None => return,
        };

        if !node.contains(Property::FF) {
            result.warnings.push(ValidationError::RootMissingProperty {
                prop: "FF".into(),
                node_idx: root_idx,
            });
        }
        if !node.contains(Property::SZ) {
            result.warnings.push(ValidationError::RootMissingProperty {
                prop: "SZ".into(),
                node_idx: root_idx,
            });
        }
        if node.contains(Property::B) {
            result
                .warnings
                .push(ValidationError::RootContainsMove { node_idx: root_idx });
        }
        if node.contains(Property::W) {
            result
                .warnings
                .push(ValidationError::RootContainsMove { node_idx: root_idx });
        }
    }

    /// 解析根节点元数据
    ///
    /// 提取棋盘大小和让子数
    fn parse_root_metadata(
        &self,
        tree: &GameTree,
        root_idx: usize,
        result: &mut ValidationResult,
    ) -> Result<(u8, u8), ()> {
        let node = tree.get_node(root_idx).ok_or(())?;
        let board_size = match node.get_first(Property::SZ) {
            Some(s) => {
                let sz = s.split(':').next().unwrap_or(s);
                match sz.parse::<u8>() {
                    Ok(sz) if (2..=26).contains(&sz) => sz,
                    _ => {
                        result.errors.push(ValidationError::InvalidBoardSize {
                            value: s.clone(),
                            node_idx: root_idx,
                        });
                        return Err(());
                    }
                }
            }
            None => 19,
        };
        if ![9, 13, 19].contains(&board_size) {
            result.warnings.push(ValidationError::NonStandardBoardSize {
                value: board_size,
                node_idx: root_idx,
            });
        }
        let handicap = node
            .get_first(Property::HA)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        Ok((board_size, handicap))
    }

    /// 应用初始摆子（AB/AW/AE）
    ///
    /// 返回 (board, errors)，errors 包含摆子相关的验证错误
    fn apply_setup(
        &self,
        board: &Board,
        node: &crate::sgf::tree::Node,
        size: u8,
        node_idx: usize,
    ) -> (Board, Vec<ValidationError>) {
        let mut b = board.clone();
        let mut errors = Vec::new();

        let mut ab_points: HashSet<Point> = HashSet::new();
        let mut aw_points: HashSet<Point> = HashSet::new();

        for (prop, values) in &node.data {
            match *prop {
                Property::AB | Property::AW => {
                    let is_ab = *prop == Property::AB;

                    for coord in values {
                        if let Some(pt) = Point::from_sgf(coord, size) {
                            let already_in_ab = ab_points.contains(&pt);
                            let already_in_aw = aw_points.contains(&pt);
                            let already_placed = already_in_ab || already_in_aw;
                            let conflict_with_other =
                                (is_ab && already_in_aw) || (!is_ab && already_in_ab);

                            if conflict_with_other {
                                errors.push(ValidationError::SetupOverwritesStone {
                                    coord: coord.clone(),
                                    node_idx,
                                });
                            } else if already_placed {
                            } else {
                                b.set(
                                    pt,
                                    if is_ab {
                                        ModelColor::Black
                                    } else {
                                        ModelColor::White
                                    },
                                );
                                if is_ab {
                                    ab_points.insert(pt);
                                } else {
                                    aw_points.insert(pt);
                                }
                            }
                        }
                    }
                }
                Property::AE => {
                    for coord in values {
                        if let Some(pt) = Point::from_sgf(coord, size) {
                            b.remove(pt);
                            ab_points.remove(&pt);
                            aw_points.remove(&pt);
                        }
                    }
                }
                _ => {}
            }
        }
        (b, errors)
    }

    /// 验证单个节点
    ///
    /// 递归验证节点及其子节点
    fn validate_node(
        &self,
        tree: &GameTree,
        idx: usize,
        board: &Board,
        is_root: bool,
        board_size: u8,
        handicap: u8,
        mut next_turn: ModelColor,
        mut ko_point: Option<Point>,
        mut last_was_pass: bool,
        result: &mut ValidationResult,
    ) {
        let node = match tree.get_node(idx) {
            Some(n) => n,
            None => {
                result.errors.push(ValidationError::InvalidNodeReference {
                    index: idx,
                    context: "validation".into(),
                });
                return;
            }
        };

        let mut current_board = board.clone();
        if is_root && handicap > 1 {
            next_turn = ModelColor::White;
        }

        let mut has_move = false;
        let mut has_setup = false;
        for prop in node.data.keys() {
            match prop {
                Property::B | Property::W => has_move = true,
                Property::AB | Property::AW | Property::AE => has_setup = true,
                _ => {}
            }
        }
        if has_move && has_setup {
            result
                .errors
                .push(ValidationError::SetupAndMoveMixed { node_idx: idx });
        }

        let mut seen = HashSet::new();
        for (prop, values) in &node.data {
            if !seen.insert(prop.clone()) {
                result.warnings.push(ValidationError::DuplicateProperty {
                    prop: prop.to_string(),
                    node_idx: idx,
                });
            }
            if self.strict && !prop.is_known() {
                result.warnings.push(ValidationError::UnknownProperty {
                    prop: prop.to_string(),
                    node_idx: idx,
                });
            }

            match *prop {
                Property::B | Property::W => {
                    let expected = if *prop == Property::B {
                        ModelColor::Black
                    } else {
                        ModelColor::White
                    };
                    if expected != next_turn {
                        if !(handicap > 1
                            && is_root
                            && expected == ModelColor::Black
                            && next_turn == ModelColor::White)
                        {
                            result.errors.push(ValidationError::TurnOrderViolation {
                                expected: next_turn,
                                actual: expected,
                                node_idx: idx,
                            });
                        }
                    }

                    let coord = values.first().map(|s| s.as_str()).unwrap_or("");
                    if coord.is_empty() {
                        if last_was_pass {
                            result
                                .errors
                                .push(ValidationError::DoublePassWithoutResult { node_idx: idx });
                        }
                        last_was_pass = true;
                        ko_point = None;
                    } else {
                        last_was_pass = false;
                        match Point::from_sgf(coord, board_size) {
                            Some(pt) => {
                                let mv = Move::new(expected, pt);
                                match current_board.apply_move(&mv, ko_point, false) {
                                    Ok((_captured, new_ko)) => {
                                        ko_point = new_ko;
                                    }
                                    Err(e) => match e {
                                        IllegalMoveError::OutOfBounds => {
                                            result.errors.push(
                                                ValidationError::CoordinateOutOfBounds {
                                                    coord: coord.into(),
                                                    board_size,
                                                    node_idx: idx,
                                                },
                                            );
                                        }
                                        IllegalMoveError::Occupied => {
                                            result.errors.push(ValidationError::PointOccupied {
                                                coord: coord.into(),
                                                node_idx: idx,
                                            });
                                        }
                                        IllegalMoveError::KoViolation
                                        | IllegalMoveError::Suicide
                                        | IllegalMoveError::InvalidMove => {
                                            result.errors.push(
                                                ValidationError::InvalidPropertyValue {
                                                    prop: prop.to_string(),
                                                    value: coord.into(),
                                                    node_idx: idx,
                                                },
                                            );
                                        }
                                    },
                                }
                            }
                            None => {
                                result.errors.push(ValidationError::InvalidPropertyValue {
                                    prop: prop.to_string(),
                                    value: coord.into(),
                                    node_idx: idx,
                                });
                            }
                        }
                    }
                    if let Some(pl) = node.get_first(Property::PL) {
                        if pl == "W" {
                            next_turn = ModelColor::White;
                        } else if pl == "B" {
                            next_turn = ModelColor::Black;
                        }
                    } else {
                        next_turn = expected.opposite();
                    }
                }
                Property::AB | Property::AW => {
                    let color = if *prop == Property::AB {
                        ModelColor::Black
                    } else {
                        ModelColor::White
                    };
                    for coord in values {
                        if let Some(pt) = Point::from_sgf(coord, board_size) {
                            if pt.is_valid(board_size) {
                                current_board.set(pt, color);
                            }
                        }
                    }
                }
                Property::AE => {
                    for coord in values {
                        if let Some(pt) = Point::from_sgf(coord, board_size) {
                            if pt.is_valid(board_size) {
                                current_board.remove(pt);
                            }
                        }
                    }
                }
                Property::KM => {
                    for v in values {
                        if v.parse::<f32>().is_err()
                            || v.parse::<f32>().unwrap() < -100.0
                            || v.parse::<f32>().unwrap() > 100.0
                        {
                            result.errors.push(ValidationError::InvalidPropertyValue {
                                prop: "KM".into(),
                                value: v.clone(),
                                node_idx: idx,
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        for &child in tree.get_children(idx) {
            self.validate_node(
                tree,
                child,
                &current_board,
                false,
                board_size,
                handicap,
                next_turn,
                ko_point,
                last_was_pass,
                result,
            );
        }
    }
}

impl Default for SgfValidator {
    fn default() -> Self {
        Self::new()
    }
}

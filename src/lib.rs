//!
//! # Go Game Library - 围棋 SGF 编辑器库
//!
//! 提供完整的围棋棋谱管理功能，包括 SGF 解析、编辑、验证和 GUI 界面。
//!
//! # 核心功能
//! - **SGF FF4 格式**：完整支持 Smart Game Format 第4版
//! - **棋谱编辑**：着法添加、撤销重做、变体分支管理
//! - **让子棋**：支持让子数设置（2-9子）
//! - **摆子模式**：自由放置棋子，不受围棋规则限制
//! - **标记系统**：支持多种视觉标记（圆、三角、方框等）
//!
//! # 模块结构
//! - [`board`]：棋盘状态管理、着法合法性检查、劫规则实现
//! - [`model`]：围棋基本数据模型（棋子颜色、坐标、着法）
//! - [`record`]：对局记录管理，包含游戏树和棋盘状态
//! - [`sgf`]：SGF 格式解析、导出、验证
//!
//! # 示例
//! ```
//! use go_game::{parse, export, validate, GoRecord};
//!
//! // 解析 SGF
//! let sgf = "(;FF[4]SZ[19]KM[6.5];B[pd];W[dd])";
//! let tree = parse(sgf).unwrap();
//!
//! // 创建对局记录
//! let mut record = GoRecord::new(19);
//! record.add_move(go_game::Move::new(go_game::Color::Black, go_game::Point::new(3, 3))).unwrap();
//!
//! // 导出为 SGF
//! let exported = export(&record.tree).unwrap();
//! ```
//!
//! # GUI 使用
//! ```
//! // 运行 GUI 编辑器
//! // 编译时启用 `gui` feature 或直接运行二进制程序
//! ```

pub mod board;
pub mod error;
pub mod model;
pub mod prelude;
pub mod record;
pub mod sgf;

pub use board::{Board, IllegalMoveError};
pub use error::GoError;
pub use model::{Color, Move, Point};
pub use record::{GameInfo, GoRecord, NodeInfo, StoneMark, default_komi};
pub use sgf::{
    GameTree, Node, ParseError, Property, SgfExporter, SgfParser, SgfValidator, TreeError,
    ValidationError, ValidationResult,
};
pub use sgf::{export, parse, validate, validate_with_strict};

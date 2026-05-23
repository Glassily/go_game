//! # Board - 棋盘模块
//!
//! 提供围棋棋盘的状态管理和着法合法性检查。
//!
//! # 核心功能
//! - 棋盘状态存储（黑子、白子、空点）
//! - 棋子连通性分析（气的计算）
//! - 着法合法性检查（自杀、劫、打劫）
//! - 棋子提吃处理

mod board;

pub use board::Board;
pub use board::IllegalMoveError;

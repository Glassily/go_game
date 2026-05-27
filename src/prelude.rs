//! 库的预导入（prelude）——常用类型与错误的便捷导出
//! 使用示例：`use go_game::prelude::*;`

pub use crate::board::{Board, IllegalMoveError};
pub use crate::error::GoError;
pub use crate::model::{Color, Move, Point};
pub use crate::record::{GameInfo, GoRecord, NodeInfo, StoneMark, default_komi};
pub use crate::sgf::{GameTree, Node, ParseError, Property};

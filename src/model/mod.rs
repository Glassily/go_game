//! # Model - 数据模型模块
//!
//! 定义围棋的核心数据类型。
//!
//! # 模块组成
//! - [`Point`]：棋盘坐标（0-based 索引）
//! - [`Color`]：棋子颜色（黑/白）
//! - [`Move`]：着法（颜色 + 位置）

mod color;
mod mv;
mod point;

pub use color::Color;
pub use mv::Move;
pub use point::Point;

//! # SGF - Smart Game Format 模块
//!
//! 提供 SGF（Smart Game Format）格式的完整支持。
//!
//! # 功能列表
//! - **解析**：[`parse()`] 函数解析 SGF 字符串
//! - **导出**：[`export()`] 函数将游戏树转为 SGF 字符串
//! - **验证**：[`validate()`] 函数检查棋谱合法性
//!
//! # SGF FF4 标准
//! 支持 SGF FF4 规定的所有属性类型：
//! - 游戏设置：GM, FF, SZ, KM, HA, RU
//! - 玩家信息：PB, PW, BR, WR, BT, WT
//! - 对局信息：DT, EV, RO, PC, RE, GN, US
//! - 棋步：B, W, TB, TW
//! - 摆子：AB, AE, AW, PL
//! - 标记：C, DM, GW, GB, GC, HO, UC, BM, TE, DO, IT
//! - 视觉标记：LB, SL, CR, SQ, TR, MA, LN, AR
//!
//! # 示例
//! ```
//! use go_game::parse;
//!
//! let sgf = "(;FF[4]SZ[19]KM[6.5];B[pd];W[dd])";
//! let tree = parse(sgf).unwrap();
//! ```

mod exporter;
mod parser;
mod property;
mod tree;
mod validator;

pub use exporter::SgfExporter;
pub use parser::{ParseError, SgfParser};
pub use property::Property;
pub use tree::{GameTree, Node, TreeError};
pub use validator::{SgfValidator, ValidationError, ValidationResult};

/// 解析 SGF 格式字符串
///
/// # 参数
/// - `sgf`: SGF 格式的字符串
///
/// # 返回
/// 解析成功返回 [`GameTree`]，失败返回 [`ParseError`]
///
/// # 示例
/// ```
/// use go_game::parse;
///
/// let sgf = "(;FF[4]SZ[19]KM[6.5];B[pd];W[dd])";
/// let tree = parse(sgf).unwrap();
/// ```
pub fn parse(sgf: &str) -> Result<GameTree, crate::GoError> {
    SgfParser::new(sgf).parse().map_err(Into::into)
}

/// 导出游戏树为 SGF 格式字符串
///
/// # 参数
/// - `tree`: 游戏树引用
///
/// # 返回
/// SGF 格式的字符串
pub fn export(tree: &GameTree) -> Result<String, crate::GoError> {
    SgfExporter::new(tree).export()
}

/// 验证游戏树的有效性
///
/// 检查棋谱的合法性，包括：
/// - 着法顺序是否正确
/// - 棋盘大小是否一致
/// - 让子棋的第一手是否为白棋
///
/// # 参数
/// - `tree`: 要验证的游戏树
///
/// # 返回
/// [`ValidationResult`]，包含验证结果和警告/错误信息
pub fn validate(tree: &GameTree) -> ValidationResult {
    SgfValidator::new().validate(tree)
}

/// 验证游戏树（严格模式）
///
/// 严格模式下，未知属性将被报告为警告。
///
/// # 参数
/// - `tree`: 要验证的游戏树
///
/// # 返回
/// [`ValidationResult`]
pub fn validate_with_strict(tree: &GameTree) -> ValidationResult {
    SgfValidator::new().strict().validate(tree)
}

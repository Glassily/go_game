use std::fmt::Display;

/// 棋子颜色枚举
///
/// 表示围棋中的黑白双方
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    /// 黑子 ●
    Black,
    /// 白子 ○
    White,
}

impl Color {
    /// 从字符串创建颜色
    ///
    /// - `B` 或 `b` → 黑子
    /// - `W` 或 `w` → 白子
    /// - 其他字符串 → None
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "B" | "b" => Some(Color::Black),
            "W" | "w" => Some(Color::White),
            _ => None,
        }
    }

    /// 切换到对手的颜色
    pub fn opposite(&self) -> Self {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Black => write!(f, "B"),
            Color::White => write!(f, "W"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_fmt() {
        let w = Color::White;
        let b = Color::Black;
        assert_eq!(w, b.opposite());

        assert_eq!("W", w.to_string());
        assert_eq!("B", b.to_string());

        assert_eq!(Color::from_str("W").unwrap(), w);
        assert_eq!(Color::from_str("w").unwrap(), w);
        assert!(Color::from_str("s").is_none());

        assert_eq!(Color::from_str("B").unwrap(), b);
        assert_eq!(Color::from_str("b").unwrap(), b);
    }
}

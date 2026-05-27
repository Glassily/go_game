use std::fmt::Display;

use crate::model::{Color, Point};

/// 围棋着法结构体
///
/// 表示围棋中的一步棋，可以是落子或 Pass
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// 执行着法的一方颜色
    pub color: Color,
    /// 落子位置，None 表示 Pass
    pub point: Option<Point>,
}

impl Move {
    /// 创建 Pass 着法
    pub fn pass(color: Color) -> Self {
        Self { color, point: None }
    }

    /// 创建落子着法
    pub fn new(color: Color, point: Point) -> Self {
        Self {
            color,
            point: Some(point),
        }
    }

    /// 创建带边界验证的着法
    ///
    /// 仅当落子位置在棋盘范围内时才创建成功
    pub fn new_valid(color: Color, point: Point, board_size: u8) -> Option<Self> {
        if point.is_valid(board_size) {
            Some(Self {
                color,
                point: Some(point),
            })
        } else {
            None
        }
    }

    /// 判断是否为 Pass
    pub fn is_pass(&self) -> bool {
        self.point.is_none()
    }

    /// 转换为 GTP 格式字符串
    ///
    /// 格式为 `{color}@{point}` 或 `{color}:pass`
    pub fn to_gtp(&self, board_size: u8) -> String {
        match self.point {
            Some(pt) => format!("{}@{}", self.color, pt.to_gtp(board_size)),
            None => format!("{}:pass", self.color),
        }
    }

    /// 从 GTP 格式字符串解析着法
    ///
    /// 格式为 `{color}@{point}` 或 `{color}:pass`
    pub fn from_gtp(s: &str, board_size: u8) -> Option<Self> {
        let parts: Vec<&str> = s.split('@').collect();
        if parts.len() == 2 {
            let color = Color::from_str(parts[0])?;
            let point = Point::from_gtp(parts[1], board_size)?;
            Some(Self::new(color, point))
        } else if s.ends_with(":pass") {
            let color_str = s.trim_end_matches(":pass");
            let color = Color::from_str(color_str)?;
            Some(Self::pass(color))
        } else {
            None
        }
    }

    /// 转换为 SGF 格式字符串
    ///
    /// 格式为 `{color}[{point}]` 或 `{color}[]`
    pub fn to_sgf(&self) -> String {
        match self.point {
            Some(pt) => format!("{}[{}]", self.color, pt.to_sgf()),
            None => format!("{}[]", self.color),
        }
    }

    /// 从SGF字符串位置值解析着法
    /// 
    /// 空字符串表示 pass
    pub fn form_sgf_val(s: &str, color: Color, board_size: u8) -> Option<Self> {
        if s.is_empty() {
            Some(Move::pass(color))
        } else {
            Point::from_sgf(s, board_size).map(|pt| Move::new(color, pt))
        }
    }

    /// 从SGF字符串解析着法
    ///
    /// 例如 "B[dd]" 表示黑子在 D4 落子，"W[]" 表示白子 Pass
    pub fn from_sgf(s: &str, board_size: u8) -> Option<Self> {
        let color_str = &s[0..1];
        let color = Color::from_str(color_str)?;
        let point_str = &s[1..];
        if point_str.is_empty() || point_str == "[]" {
            Some(Self::pass(color))
        } else {
            let point_str = point_str.trim_start_matches('[').trim_end_matches(']');
            let point = Point::from_sgf(point_str, board_size)?;
            Some(Self::new(color, point))
        }
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.point {
            Some(pt) => write!(f, "{}@{}", self.color, pt),
            None => write!(f, "{}:pass", self.color),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_creation() {
        let mv1 = Move::new(Color::Black, Point { x: 3, y: 3 });
        assert_eq!(mv1.color, Color::Black);
        assert_eq!(mv1.point, Some(Point { x: 3, y: 3 }));

        let mv2 = Move::pass(Color::White);
        assert_eq!(mv2.color, Color::White);
        assert!(mv2.is_pass());
    }

    #[test]
    fn test_is_pass() {
        let pass = Move::pass(Color::Black);
        assert!(pass.is_pass());

        let move_play = Move::new(Color::White, Point::new(4, 4));
        assert!(!move_play.is_pass());
    }

    #[test]
    fn test_new_valid() {
        let board_size = 19;

        let valid_move = Move::new_valid(Color::Black, Point::new(0, 0), board_size);
        assert!(valid_move.is_some());
        assert_eq!(valid_move.unwrap().color, Color::Black);

        let valid_move_edge = Move::new_valid(Color::White, Point::new(18, 18), board_size);
        assert!(valid_move_edge.is_some());

        let invalid_move = Move::new_valid(Color::Black, Point::new(19, 0), board_size);
        assert!(invalid_move.is_none());

        let invalid_move2 = Move::new_valid(Color::White, Point::new(0, 19), board_size);
        assert!(invalid_move2.is_none());
    }

    #[test]
    fn test_to_gtp() {
        let board_size = 19;

        let mv = Move::new(Color::Black, Point::new(3, 15));
        assert_eq!(mv.to_gtp(board_size), "B@D4");

        let pass_mv = Move::pass(Color::White);
        assert_eq!(pass_mv.to_gtp(board_size), "W:pass");

        let corner = Move::new(Color::White, Point::new(0, 0));
        assert_eq!(corner.to_gtp(board_size), "W@A19");

        let corner2 = Move::new(Color::Black, Point::new(18, 18));
        assert_eq!(corner2.to_gtp(board_size), "B@T1");
    }

    #[test]
    fn test_from_gtp() {
        let board_size = 19;

        let mv = Move::from_gtp("B@D4", board_size).unwrap();
        assert_eq!(mv.color, Color::Black);
        assert_eq!(mv.point, Some(Point::new(3, 15)));

        let pass_mv = Move::from_gtp("W:pass", board_size).unwrap();
        assert_eq!(pass_mv.color, Color::White);
        assert!(pass_mv.is_pass());

        let invalid = Move::from_gtp("invalid", board_size);
        assert!(invalid.is_none());

        let no_pass = Move::from_gtp("B", board_size);
        assert!(no_pass.is_none());
    }

    #[test]
    fn test_gtp_roundtrip() {
        let board_size = 19;
        let moves = vec![
            Move::new(Color::Black, Point::new(3, 15)),
            Move::pass(Color::White),
            Move::new(Color::White, Point::new(0, 0)),
            Move::new(Color::Black, Point::new(18, 18)),
        ];

        for mv in moves {
            let gtp_str = mv.to_gtp(board_size);
            let parsed = Move::from_gtp(&gtp_str, board_size).unwrap();
            assert_eq!(mv, parsed, "GTP roundtrip failed for {:?}", mv);
        }
    }

    #[test]
    fn test_to_sgf() {
        let mv = Move::new(Color::Black, Point::new(3, 15));
        assert_eq!(mv.to_sgf(), "B[dp]");

        let pass_mv = Move::pass(Color::White);
        assert_eq!(pass_mv.to_sgf(), "W[]");

        let corner = Move::new(Color::White, Point::new(0, 0));
        assert_eq!(corner.to_sgf(), "W[aa]");

        let corner2 = Move::new(Color::Black, Point::new(18, 18));
        assert_eq!(corner2.to_sgf(), "B[ss]");
    }

    #[test]
    fn test_from_sgf() {
        let board_size = 19;

        let mv = Move::from_sgf("B[dp]", board_size).unwrap();
        assert_eq!(mv.color, Color::Black);
        assert_eq!(mv.point, Some(Point::new(3, 15)));

        let pass_mv = Move::from_sgf("W[]", board_size).unwrap();
        assert_eq!(pass_mv.color, Color::White);
        assert!(pass_mv.is_pass());

        let corner = Move::from_sgf("W[aa]", board_size).unwrap();
        assert_eq!(corner.point, Some(Point::new(0, 0)));

        let invalid = Move::from_sgf("X[dp]", board_size);
        assert!(invalid.is_none());

        let invalid_coords = Move::from_sgf("B[tt]", board_size);
        assert!(invalid_coords.is_none());
    }

    #[test]
    fn test_sgf_roundtrip() {
        let board_size = 19;
        let moves = vec![
            Move::new(Color::Black, Point::new(3, 15)),
            Move::pass(Color::White),
            Move::new(Color::White, Point::new(0, 0)),
            Move::new(Color::Black, Point::new(18, 18)),
        ];

        for mv in moves {
            let sgf_str = mv.to_sgf();
            let parsed = Move::from_sgf(&sgf_str, board_size).unwrap();
            assert_eq!(mv, parsed, "SGF roundtrip failed for {:?}", mv);
        }
    }

    #[test]
    fn test_display() {
        let mv = Move::new(Color::Black, Point::new(3, 15));
        assert_eq!(format!("{}", mv), "B@(3, 15)");

        let pass_mv = Move::pass(Color::White);
        assert_eq!(format!("{}", pass_mv), "W:pass");
    }

    #[test]
    fn test_partial_eq() {
        let mv1 = Move::new(Color::Black, Point::new(3, 3));
        let mv2 = Move::new(Color::Black, Point::new(3, 3));
        let mv3 = Move::new(Color::White, Point::new(3, 3));
        let mv4 = Move::new(Color::Black, Point::new(4, 3));

        assert_eq!(mv1, mv2);
        assert_ne!(mv1, mv3);
        assert_ne!(mv1, mv4);

        let pass1 = Move::pass(Color::Black);
        let pass2 = Move::pass(Color::Black);
        assert_eq!(pass1, pass2);
    }

    #[test]
    fn test_clone_copy() {
        let mv = Move::new(Color::Black, Point::new(3, 3));
        let mv_clone = mv;
        let mv_copy = mv;

        assert_eq!(mv, mv_clone);
        assert_eq!(mv, mv_copy);
    }
}

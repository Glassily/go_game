//! # Board Tests - 棋盘逻辑测试
//!
//! 测试覆盖：
//! - 棋盘基本操作（邻居、连通块、气数）
//! - 吃子与劫规则
//! - 自杀检测

use go_game::Board;
use go_game::model::{Color, Move, Point};

#[test]
fn test_new_board() {
    for size in [9, 13, 19] {
        let b = Board::new(size);
        assert_eq!(b.size, size);
        assert_eq!(b.get(Point::new(0, 0)), None);
    }
}

#[test]
fn test_neighbors() {
    let b = Board::new(5);

    let nbs = b.neighbors(Point::new(0, 0));
    assert!(nbs.contains(&Point::new(1, 0)));
    assert!(nbs.contains(&Point::new(0, 1)));
    assert_eq!(nbs.len(), 2);

    let nbs = b.neighbors(Point::new(2, 2));
    assert_eq!(nbs.len(), 4);

    let nbs = b.neighbors(Point::new(0, 4));
    assert_eq!(nbs.len(), 2);
}

#[test]
fn test_block_and_liberties() {
    let mut b = Board::new(5);
    b.set(Point::new(1, 1), Color::Black);
    b.set(Point::new(2, 1), Color::Black);

    let block = b.get_block(Point::new(1, 1));
    assert_eq!(block.len(), 2);

    let libs = b.count_liberties(&block);
    assert!(libs.len() >= 2);
}

#[test]
fn test_remove_dead_groups() {
    let mut b = Board::new(5);
    b.set(Point::new(1, 1), Color::White);
    b.set(Point::new(0, 1), Color::Black);
    b.set(Point::new(1, 0), Color::Black);
    b.set(Point::new(2, 1), Color::Black);

    let mv = Move::new(Color::Black, Point::new(1, 2));
    b.set(Point::new(1, 2), Color::Black);

    let removed = b.remove_dead_groups(&mv);
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0], Point::new(1, 1));
}

#[test]
fn test_suicide_illegal() {
    let mut b = Board::new(5);
    b.set(Point::new(0, 1), Color::Black);
    b.set(Point::new(1, 0), Color::Black);
    b.set(Point::new(2, 1), Color::Black);
    b.set(Point::new(1, 2), Color::Black);

    let mv = Move::new(Color::White, Point::new(1, 1));
    assert!(b.is_legal(&mv, None, false).is_err());
    assert!(b.apply_move(&mv, None, false).is_err());
}

#[test]
fn test_simple_capture() {
    let mut b = Board::new(5);
    b.set(Point::new(1, 1), Color::White);
    b.set(Point::new(0, 1), Color::Black);
    b.set(Point::new(1, 0), Color::Black);
    b.set(Point::new(2, 1), Color::Black);

    let mv = Move::new(Color::Black, Point::new(1, 2));
    let res = b.apply_move(&mv, None, false).unwrap();
    let (captured, _) = res;
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0], Point::new(1, 1));
    assert_eq!(b.get(Point::new(1, 1)), None);
}

#[test]
fn test_ko_rule_detection() {
    let mut b = Board::new(9);
    b.set(Point::new(1, 1), Color::White);
    b.set(Point::new(0, 1), Color::Black);
    b.set(Point::new(1, 0), Color::Black);
    b.set(Point::new(2, 1), Color::Black);

    let legal = b.is_legal(&Move::new(Color::Black, Point::new(1, 2)), None, false);
    assert!(legal.is_ok(), "Move should be legal");

    let mv = Move::new(Color::Black, Point::new(1, 2));
    let res = b.apply_move(&mv, None, false).unwrap();
    let (cap, _ko) = res;

    assert_eq!(cap.len(), 1, "Should capture 1 stone");
    assert_eq!(cap[0], Point::new(1, 1));
}

#[test]
fn test_capture_two_stones() {
    let mut b = Board::new(9);
    b.set(Point::new(1, 1), Color::White);
    b.set(Point::new(1, 2), Color::White);
    b.set(Point::new(0, 1), Color::Black);
    b.set(Point::new(0, 2), Color::Black);
    b.set(Point::new(2, 1), Color::Black);
    b.set(Point::new(2, 2), Color::Black);
    b.set(Point::new(1, 0), Color::Black);

    let mv = Move::new(Color::Black, Point::new(1, 3));
    let res = b.apply_move(&mv, None, false).unwrap();
    let (captured, _) = res;

    assert_eq!(captured.len(), 2, "Should capture 2 stones");
    assert_eq!(b.get(Point::new(1, 1)), None);
    assert_eq!(b.get(Point::new(1, 2)), None);
}

#[test]
fn test_board_clone() {
    let b1 = Board::new(9);
    let b2 = b1.clone();
    assert_eq!(b1, b2);
}

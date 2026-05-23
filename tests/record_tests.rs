//! # Record Tests - 棋谱记录测试
//!
//! 测试覆盖：
//! - 记录创建与配置（棋盘大小、让子、贴目）
//! - 着法添加、撤销、重做
//! - 导航操作（首步、末步、上一步、下一步）
//! - 变体与分支管理
//! - SGF 导入导出
//! - 注释与游戏信息

use go_game::{Color, GoRecord, Move, Point, Property, export, parse};

#[test]
fn test_record_creation_with_different_sizes() {
    for size in [9, 13, 19] {
        let record = GoRecord::new(size);
        assert_eq!(record.board_size(), size);
        assert_eq!(record.board.size, size);
        assert!(record.tree.get_root().is_some());
    }
}

#[test]
fn test_default_record_is_19x19() {
    let record = GoRecord::default();
    assert_eq!(record.board_size(), 19);
}

#[test]
fn test_record_root_properties() {
    let record = GoRecord::new(13);
    let root_idx = record.tree.get_root().unwrap();
    let root = record.tree.get_node(root_idx).unwrap();

    assert_eq!(root.get_first(Property::GM), Some(&"1".to_string()));
    assert_eq!(root.get_first(Property::FF), Some(&"4".to_string()));
    assert_eq!(root.get_first(Property::SZ), Some(&"13".to_string()));
    assert_eq!(root.get_first(Property::RU), Some(&"Japanese".to_string()));
    assert_eq!(root.get_first(Property::KM), Some(&"6.5".to_string()));
}

#[test]
fn test_set_root_property() {
    let mut record = GoRecord::new(9);
    record.set_root_property(Property::PB, vec!["AlphaGo".to_string()]);
    record.set_root_property(Property::PW, vec!["Lee Sedol".to_string()]);

    let info = record.get_game_info();
    assert_eq!(info.black, Some("AlphaGo".to_string()));
    assert_eq!(info.white, Some("Lee Sedol".to_string()));
}

// ============================================================================
// 着法操作测试
// ============================================================================

#[test]
fn test_next_to_move_starts_with_black() {
    let record = GoRecord::default();
    assert_eq!(record.next_to_move(), Color::Black);
}

#[test]
fn test_add_single_move() {
    let mut record = GoRecord::default();
    let pt = Point::new(3, 3);
    let mv = Move::new(Color::Black, pt);

    record.add_move(mv).unwrap();

    assert_eq!(record.board.get(pt), Some(Color::Black));
    assert_eq!(record.next_to_move(), Color::White);
}

#[test]
fn test_add_multiple_moves() {
    let mut record = GoRecord::default();

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    assert_eq!(record.next_to_move(), Color::White);

    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    assert_eq!(record.next_to_move(), Color::Black);

    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();
    assert_eq!(record.next_to_move(), Color::White);

    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(4, 3)), Some(Color::White));
    assert_eq!(record.board.get(Point::new(3, 4)), Some(Color::Black));
}

#[test]
fn test_add_pass_move() {
    let mut record = GoRecord::default();

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record.add_move(Move::pass(Color::White)).unwrap();

    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(4, 3)), None);
}

#[test]
fn test_cannot_place_on_occupied_point() {
    let mut record = GoRecord::default();
    let pt = Point::new(3, 3);

    record.add_move(Move::new(Color::Black, pt)).unwrap();
    let result = record.add_move(Move::new(Color::White, pt));

    assert!(result.is_err());
}

// ============================================================================
// 吃子测试
// ============================================================================

#[test]
fn test_capture_basic() {
    let mut record = GoRecord::new(9);

    record
        .add_move(Move::new(Color::White, Point::new(1, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(0, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 0)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(2, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(5, 5)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 2)))
        .unwrap();

    assert_eq!(record.board.get(Point::new(1, 1)), None);
    assert_eq!(record.black_captures, 1);
}

// ============================================================================
// 让子棋测试
// ============================================================================

#[test]
fn test_handicap_creation() {
    for ha in 2..=9 {
        let record = GoRecord::new(19).handicap(ha);
        assert_eq!(record.get_handicap(), ha);
        assert_eq!(record.next_to_move(), Color::White);
    }
}

#[test]
fn test_handicap_stones_placement() {
    let record2 = GoRecord::new(19).handicap(2);
    assert_eq!(record2.board.get(Point::new(15, 3)), Some(Color::Black));
    assert_eq!(record2.board.get(Point::new(3, 15)), Some(Color::Black));

    let record3 = GoRecord::new(19).handicap(3);
    assert_eq!(record3.board.get(Point::new(15, 3)), Some(Color::Black));
    assert_eq!(record3.board.get(Point::new(3, 15)), Some(Color::Black));
    assert_eq!(record3.board.get(Point::new(3, 3)), Some(Color::Black));

    let record4 = GoRecord::new(19).handicap(4);
    assert_eq!(record4.board.get(Point::new(15, 15)), Some(Color::Black));

    let record5 = GoRecord::new(19).handicap(5);
    assert_eq!(record5.board.get(Point::new(9, 9)), Some(Color::Black));
}

#[test]
fn test_handicap_cannot_place_black_first() {
    let mut record = GoRecord::new(19).handicap(2);
    let result = record.add_move(Move::new(Color::Black, Point::new(9, 9)));
    assert!(result.is_err());
}

#[test]
fn test_handicap_white_can_play() {
    let mut record = GoRecord::new(19).handicap(2);
    record
        .add_move(Move::new(Color::White, Point::new(9, 9)))
        .unwrap();
    assert_eq!(record.board.get(Point::new(9, 9)), Some(Color::White));
    assert_eq!(record.next_to_move(), Color::Black);
}

#[test]
fn test_handicap_export_sgf() {
    let record = GoRecord::new(19).handicap(2);
    let sgf = export(&record.tree);
    assert!(sgf.contains("HA[2]"));
    assert!(sgf.contains("AB["));
}

#[test]
fn test_handicap_load_sgf() {
    let sgf_str = "(;FF[4]SZ[9]HA[2]KM[0.5]AB[cg][gg];W[ee];B[dd])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.get_handicap(), 2);
    assert_eq!(record.next_to_move(), Color::White);
    assert_eq!(record.board.get(Point::new(2, 6)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(6, 6)), Some(Color::Black));
}

// ============================================================================
// 导航测试
// ============================================================================

#[test]
fn test_go_first() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    record.go_first();
    assert!(record.current_index().is_some());
    assert!(record.get_current_move_info().is_none());
}

#[test]
fn test_go_last() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    record.go_last();

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
    assert_eq!(info.1, Some(Point::new(3, 4)));
    assert_eq!(info.2, 3);
}

#[test]
fn test_go_next() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    record.go_first();
    record.go_next();

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
    assert_eq!(info.1, Some(Point::new(3, 3)));
}

#[test]
fn test_go_prev() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    record.go_last();
    record.go_prev();

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
    assert_eq!(info.1, Some(Point::new(3, 3)));
}

#[test]
fn test_go_to() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    let root_idx = record.tree.get_root().unwrap();
    let children = record.tree.get_children(root_idx);
    record.go_to(children[0]);

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
}

// ============================================================================
// 撤销重做测试
// ============================================================================

#[test]
fn test_undo_basic() {
    let mut record = GoRecord::default();
    let pt = Point::new(3, 3);

    record.add_move(Move::new(Color::Black, pt)).unwrap();
    assert!(record.can_undo());

    record.undo();

    assert!(!record.can_undo());
    assert_eq!(record.board.get(pt), None);
}

#[test]
fn test_redo_basic() {
    let mut record = GoRecord::default();
    let pt = Point::new(3, 3);

    record.add_move(Move::new(Color::Black, pt)).unwrap();
    record.undo();
    assert!(record.can_redo());

    record.redo();

    assert!(!record.can_redo());
    assert_eq!(record.board.get(pt), Some(Color::Black));
}

#[test]
fn test_undo_redo_multiple() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    record.undo();
    assert!(record.can_redo());
    record.undo();
    record.undo();
    assert!(!record.can_undo());
    assert!(record.can_redo());

    record.redo();
    record.redo();
    record.redo();
    assert!(!record.can_redo());
}

#[test]
fn test_undo_after_new_move_clears_future() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    record.undo();
    assert!(record.can_redo());

    record
        .add_move(Move::new(Color::Black, Point::new(5, 3)))
        .unwrap();
    assert!(!record.can_redo());
}

#[test]
fn test_undo_preserves_captures() {
    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::White, Point::new(1, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(0, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 0)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(2, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(5, 5)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 2)))
        .unwrap();

    assert_eq!(record.black_captures, 1);

    record.undo();
    assert_eq!(record.black_captures, 0);
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));
}

#[test]
fn test_undo_then_redo_preserves_captures() {
    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::White, Point::new(1, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(0, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 0)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(2, 1)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(5, 5)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(1, 2)))
        .unwrap();

    assert_eq!(record.black_captures, 1);

    record.undo();
    record.redo();

    assert_eq!(record.black_captures, 1);
    assert_eq!(record.board.get(Point::new(1, 1)), None);
}

// ============================================================================
// SGF 导入导出测试
// ============================================================================

#[test]
fn test_export_and_parse_sgf() {
    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    let sgf = export(&record.tree);
    assert!(sgf.contains("B[dd]"));
    assert!(sgf.contains("W[ed]"));
    assert!(sgf.contains("B[de]"));
}

#[test]
fn test_load_sgf() {
    let sgf_str = "(;FF[4]SZ[9];B[dd];W[ee];B[ff])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.board_size(), 9);
    record.go_last();

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
}

#[test]
fn test_sgf_roundtrip_with_setup() {
    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::Black, Point::new(0, 0)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(1, 0)))
        .unwrap();

    let sgf = export(&record.tree);
    let tree = parse(&sgf).unwrap();

    let mut record2 = GoRecord::new(9);
    record2.load_sgf(tree);

    record2.go_last();
    assert_eq!(record2.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record2.board.get(Point::new(1, 0)), Some(Color::White));
}

// ============================================================================
// SGF 摆子测试
// ============================================================================

#[test]
fn test_record_with_ab_aw_setup() {
    let sgf_str = "(;FF[4]SZ[9];AB[aa][bb][cc];AW[dd][ee];B[ff])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.go_first();
    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::Black));

    record.go_next();
    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::White));
    assert_eq!(record.board.get(Point::new(4, 4)), Some(Color::White));

    record.go_next();
    assert_eq!(record.board.get(Point::new(5, 5)), Some(Color::Black));
}

#[test]
fn test_record_with_ae_removes_stone() {
    let sgf_str = "(;FF[4]SZ[9];AB[aa];AE[aa])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    record.go_last();

    assert_eq!(record.board.get(Point::new(0, 0)), None);
}

#[test]
fn test_record_rebuild_board_with_ae() {
    let sgf_str = "(;FF[4]SZ[9];AB[aa][bb];AE[aa];W[cc])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    record.go_last();

    assert_eq!(record.board.get(Point::new(0, 0)), None);
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::White));
}

#[test]
fn test_record_add_move_after_setup() {
    let sgf_str = "(;FF[4]SZ[9];AB[aa][bb])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    record.go_first();
    record.go_next();

    assert_eq!(record.next_to_move(), Color::White);

    record
        .add_move(Move::new(Color::White, Point::new(2, 2)))
        .unwrap();
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::White));
    assert_eq!(record.next_to_move(), Color::Black);
}

// ============================================================================
// 变体测试
// ============================================================================

#[test]
fn test_record_navigation_with_setup() {
    let sgf_str = "(;FF[4]SZ[9];AB[aa][bb];W[cc];B[dd])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.go_first();
    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::Black));

    record.go_next();
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::White));

    record.go_next();
    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
}

#[test]
fn test_record_with_variations_setup() {
    let sgf_str = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;AB[dd];W[ee]))";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.go_first();
    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));

    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));

    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::Black));
}

#[test]
fn test_record_pl_property_affects_next_to_move() {
    let sgf_str = "(;FF[4]SZ[9];B[aa];PL[W];W[bb])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    record.go_first();
    record.go_next();

    assert_eq!(record.next_to_move(), Color::White);
}

// ============================================================================
// 信息查询测试
// ============================================================================

#[test]
fn test_current_move_number() {
    let mut record = GoRecord::default();
    assert_eq!(record.current_move_number(), 0);

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    assert_eq!(record.current_move_number(), 1);

    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    assert_eq!(record.current_move_number(), 2);
}

#[test]
fn test_total_moves() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    assert_eq!(record.total_moves(), 3);
}

#[test]
fn test_get_all_moves() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    let moves = record.get_all_moves();
    assert_eq!(moves.len(), 2);
    assert_eq!(moves[0], (Color::Black, Some(Point::new(3, 3)), 1));
    assert_eq!(moves[1], (Color::White, Some(Point::new(4, 3)), 2));
}

#[test]
fn test_get_moves_to_current() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    record.go_first();
    assert_eq!(record.get_moves_to_current().len(), 0);

    record.go_next();
    assert_eq!(record.get_moves_to_current().len(), 1);

    record.go_next();
    assert_eq!(record.get_moves_to_current().len(), 2);
}

#[test]
fn test_get_current_move_info() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();

    let info = record.get_current_move_info().unwrap();
    assert_eq!(info.0, Color::Black);
    assert_eq!(info.1, Some(Point::new(3, 3)));
    assert_eq!(info.2, 1);
}

#[test]
fn test_get_current_move_info_at_root() {
    let record = GoRecord::default();
    assert!(record.get_current_move_info().is_none());
}

#[test]
fn test_mainline_single_branch() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 4)))
        .unwrap();

    let mainline = record.mainline();
    assert!(mainline.len() >= 4);
}

// ============================================================================
// 节点操作测试
// ============================================================================

#[test]
fn test_node_count() {
    let mut record = GoRecord::default();
    assert_eq!(record.node_count(), 1);

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    assert_eq!(record.node_count(), 2);

    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    assert_eq!(record.node_count(), 3);
}

#[test]
fn test_node_depth() {
    let mut record = GoRecord::default();

    let root_idx = record.tree.get_root().unwrap();
    assert_eq!(record.node_depth(root_idx), 0);

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    let first_move_idx = record.current_index().unwrap();
    assert_eq!(record.node_depth(first_move_idx), 1);

    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();
    let second_move_idx = record.current_index().unwrap();
    assert_eq!(record.node_depth(second_move_idx), 2);
}

#[test]
fn test_get_node_info() {
    let mut record = GoRecord::default();

    let root_idx = record.tree.get_root().unwrap();
    let info = record.get_node_info(root_idx).unwrap();
    assert_eq!(info.kind, 0);

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    let node_idx = record.current_index().unwrap();
    let info = record.get_node_info(node_idx).unwrap();
    assert_eq!(info.kind, 1);
}

#[test]
fn test_all_nodes() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    let nodes = record.all_nodes();
    assert!(nodes.len() >= 3);
}

#[test]
fn test_find_move_at_point() {
    let mut record = GoRecord::default();
    let pt = Point::new(3, 3);
    record.add_move(Move::new(Color::Black, pt)).unwrap();
    let node_idx = record.current_index().unwrap();

    assert_eq!(record.find_move_at_point(pt), Some(node_idx));
    assert_eq!(record.find_move_at_point(Point::new(4, 3)), None);
}

#[test]
fn test_get_variation_moves() {
    let mut record = GoRecord::default();
    assert!(record.get_variation_moves().is_empty());

    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    assert!(record.get_variation_moves().is_empty());

    record.go_first();
    assert_eq!(record.get_variation_moves().len(), 1);
}

// ============================================================================
// 注释测试
// ============================================================================

#[test]
fn test_comment_operations() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    let node_idx = record.current_index().unwrap();

    record.set_comment(node_idx, "Good move!".to_string());
    assert_eq!(record.get_comment(node_idx), Some("Good move!".to_string()));

    record.set_comment(node_idx, "".to_string());
    assert_eq!(record.get_comment(node_idx), None);
}

#[test]
fn test_comment_preserved() {
    let sgf_str = "(;FF[4]SZ[9];B[aa]C[Good move])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    record.go_first();
    record.go_next();

    let comment = record.get_comment(record.current_index().unwrap());
    assert_eq!(comment, Some("Good move".to_string()));
}

#[test]
fn test_comment_persists_after_navigation() {
    let mut record = GoRecord::default();
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    let node_idx = record.current_index().unwrap();
    record.set_comment(node_idx, "Test comment".to_string());

    record
        .add_move(Move::new(Color::White, Point::new(4, 3)))
        .unwrap();

    record.go_to(node_idx);
    assert_eq!(
        record.get_comment(node_idx),
        Some("Test comment".to_string())
    );
}

// ============================================================================
// 游戏信息测试
// ============================================================================

#[test]
fn test_game_info_operations() {
    let mut record = GoRecord::new(9);

    let mut info = go_game::GameInfo::default();
    info.black = Some("Player1".to_string());
    info.white = Some("Player2".to_string());
    info.komi = Some("6.5".to_string());
    info.result = Some("B+5.5".to_string());

    record.set_game_info(&info);

    let retrieved = record.get_game_info();
    assert_eq!(retrieved.black, Some("Player1".to_string()));
    assert_eq!(retrieved.white, Some("Player2".to_string()));
    assert_eq!(retrieved.komi, Some("6.5".to_string()));
    assert_eq!(retrieved.result, Some("B+5.5".to_string()));
}

// ============================================================================
// 棋盘状态测试
// ============================================================================

#[test]
fn test_record_board_state_after_each_move() {
    let sgf_str = "(;FF[4]SZ[5];B[aa];W[bb];B[cc])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(5);
    record.load_sgf(tree);

    record.go_first();
    assert!(record.board.get(Point::new(0, 0)).is_none());

    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));

    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));

    record.go_next();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::Black));
}

//! 回归测试：轮次推导、棋谱信息同步与多根状态一致性。

use go_game::{Color, GoRecord, Move, Point, Property, export, parse, validate};

#[test]
fn pl_at_root_is_used_by_the_first_move_and_not_treated_as_parity_adjustment() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9]PL[B];B[aa])").unwrap());

    assert_eq!(record.next_to_move(), Color::Black);
    record.last();
    assert_eq!(record.next_to_move(), Color::White);

    record
        .add_move(Move::new(Color::White, Point::new(1, 1)))
        .unwrap();
    assert_eq!(record.next_to_move(), Color::Black);
}

#[test]
fn pl_in_a_setup_node_sets_the_next_player_and_setup_alone_does_not() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9];B[aa];AB[bb]PL[W])").unwrap());
    record.last();
    assert_eq!(record.next_to_move(), Color::White);

    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9];B[aa];AB[bb])").unwrap());
    record.last();
    assert_eq!(record.next_to_move(), Color::White);
}

#[test]
fn pl_overrides_handicap_default_and_matches_the_validator() {
    let sgf = "(;FF[4]SZ[9]HA[2]AB[cc][gg]PL[B];B[dd])";
    let tree = parse(sgf).unwrap();
    assert!(validate(&tree).is_valid());

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);
    assert_eq!(record.next_to_move(), Color::Black);
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    assert_eq!(record.next_to_move(), Color::White);

    // 让子数不变时，其它信息编辑不能重置已有摆子和轮次。
    let mut info = record.get_game_info();
    info.black = Some("Player".to_string());
    info.komi = Some("7.5".to_string());
    record.set_game_info(&info).unwrap();
    assert_eq!(record.next_to_move(), Color::White);
    assert_eq!(record.get_stones().len(), 2);
    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
}

#[test]
fn pass_also_uses_the_actual_move_color() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9]PL[W];W[];B[];W[cc])").unwrap());
    record.last();
    assert_eq!(record.next_to_move(), Color::Black);
}

#[test]
fn validator_uses_pl_on_standalone_setup_nodes() {
    let sgf = "(;FF[4]SZ[9]PL[W];W[aa];AB[bb]PL[W];W[cc])";
    assert!(validate(&parse(sgf).unwrap()).is_valid());

    let invalid = "(;FF[4]SZ[9];B[aa];AB[bb];B[cc])";
    assert!(!validate(&parse(invalid).unwrap()).is_valid());
}

#[test]
fn handicap_change_before_moves_updates_only_the_current_root() {
    let mut record = GoRecord::new(9).handicap(3);
    let first_root = record.get_current_root().unwrap();
    let first_ab = record
        .tree
        .get_node(first_root)
        .unwrap()
        .get(&Property::AB)
        .cloned();

    record.add_root(9, "Japanese", "7.5", 3);
    let second_root = record.get_current_root().unwrap();
    let mut info = record.get_game_info();
    info.handicap = Some("4".to_string());
    info.black = Some("Second".to_string());
    info.komi = Some("7.5".to_string());
    record.set_game_info(&info).unwrap();

    assert_eq!(record.get_handicap(), 4);
    assert_eq!(record.get_stones().len(), 4);
    assert!(
        record
            .get_stones()
            .values()
            .all(|color| *color == Color::Black)
    );
    assert_eq!(record.board_size(), 9);
    assert_eq!(record.get_game_info().black.as_deref(), Some("Second"));
    assert_eq!(record.get_game_info().komi.as_deref(), Some("7.5"));

    assert_eq!(
        record.tree.get_node(first_root).unwrap().get(&Property::AB),
        first_ab.as_ref(),
        "第一棵树的手工摆子必须保持不变"
    );
    let second_ab = record
        .tree
        .get_node(second_root)
        .unwrap()
        .get(&Property::AB)
        .unwrap();
    assert_eq!(second_ab.len(), 4);

    record.undo();
    assert_eq!(record.get_current_root(), Some(second_root));
    assert_eq!(record.get_handicap(), 3);
    assert_eq!(record.get_stones().len(), 3);
    assert_eq!(record.get_game_info().black, None);
    assert_eq!(
        record.tree.get_node(first_root).unwrap().get(&Property::AB),
        first_ab.as_ref()
    );
}

#[test]
fn clearing_handicap_removes_generated_stones_and_rebuilds_the_board() {
    let mut record = GoRecord::new(9).handicap(3);
    let mut info = record.get_game_info();
    info.handicap = None;
    record.set_game_info(&info).unwrap();

    assert_eq!(record.get_handicap(), 0);
    assert!(record.get_stones().is_empty());
    assert!(
        record
            .tree
            .get_node(record.get_current_root().unwrap())
            .unwrap()
            .get(&Property::AB)
            .is_none()
    );
    for x in 0..9 {
        for y in 0..9 {
            assert!(record.board.get(Point::new(x, y)).is_none());
        }
    }

    record.undo();
    assert_eq!(record.get_handicap(), 3);
    assert_eq!(record.get_stones().len(), 3);
}

#[test]
fn metadata_edit_after_moves_does_not_reset_the_board() {
    let mut record = GoRecord::new(9).handicap(3);
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    let board_before = record.board.clone();
    let ab_before = record
        .tree
        .get_node(record.get_current_root().unwrap())
        .unwrap()
        .get(&Property::AB)
        .cloned();

    let mut info = record.get_game_info();
    info.black = Some("Player".to_string());
    info.komi = Some("7.5".to_string());
    record.set_game_info(&info).unwrap();

    assert_eq!(record.board, board_before);
    assert_eq!(
        record
            .tree
            .get_node(record.get_current_root().unwrap())
            .unwrap()
            .get(&Property::AB)
            .cloned(),
        ab_before
    );
    assert_eq!(record.get_handicap(), 3);
    assert_eq!(record.next_to_move(), Color::Black);
}

#[test]
fn inconsistent_handicap_change_after_moves_is_rejected_atomically() {
    let mut record = GoRecord::new(9).handicap(3);
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    let tree_before = export(&record.tree).unwrap();
    let board_before = record.board.clone();
    let undo_was_available = record.can_undo();
    let mut info = record.get_game_info();
    info.handicap = Some("4".to_string());
    info.black = Some("Should not be written".to_string());

    assert!(record.set_game_info(&info).is_err());
    assert_eq!(export(&record.tree).unwrap(), tree_before);
    assert_eq!(record.board, board_before);
    assert_eq!(record.can_undo(), undo_was_available);
    assert_eq!(record.get_game_info().black, None);
}

#[test]
fn invalid_handicap_value_is_rejected_without_side_effects() {
    let mut record = GoRecord::new(9);
    let tree_before = export(&record.tree).unwrap();
    let mut info = record.get_game_info();
    info.handicap = Some("abc".to_string());
    assert!(record.set_game_info(&info).is_err());
    assert_eq!(export(&record.tree).unwrap(), tree_before);
    assert!(!record.can_undo());
}

#[test]
fn switching_roots_switches_board_size_and_continues_with_the_right_tree() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[19];B[dd])").unwrap());
    let roots = record.get_roots().to_vec();
    assert_eq!(record.board_size(), 9);

    record.switch_to_root(roots[1]);
    assert_eq!(record.board_size(), 19);
    record.last();
    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
    assert_eq!(record.next_to_move(), Color::White);
    record
        .add_move(Move::new(Color::White, Point::new(18, 18)))
        .unwrap();
    assert_eq!(record.board.get(Point::new(18, 18)), Some(Color::White));

    record.switch_to_root(roots[0]);
    assert_eq!(record.board_size(), 9);
    record.last();
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(1, 1)), Some(Color::White));
    assert!(record.board.get(Point::new(18, 18)).is_none());

    // 回到第二棵树后仍能看到刚才添加的着法。
    record.switch_to_root(roots[1]);
    record.last();
    assert_eq!(record.board_size(), 19);
    assert_eq!(record.board.get(Point::new(18, 18)), Some(Color::White));
}

#[test]
fn undo_redo_restore_current_root_and_board_size_across_trees() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9];B[aa])(;FF[4]SZ[19];B[bb])").unwrap());
    let roots = record.get_roots().to_vec();
    let first_move = record.tree.get_children(roots[0])[0];

    record.go_to_index(first_move);
    record
        .add_move(Move::new(Color::White, Point::new(2, 2)))
        .unwrap();
    record.switch_to_root(roots[1]);
    record
        .add_move(Move::new(Color::White, Point::new(10, 10)))
        .unwrap();

    record.undo();
    assert_eq!(record.get_current_root(), Some(roots[1]));
    assert_eq!(record.board_size(), 19);
    assert_eq!(record.current_index(), Some(roots[1]));
    assert!(record.board.get(Point::new(10, 10)).is_none());

    record.undo();
    assert_eq!(record.get_current_root(), Some(roots[0]));
    assert_eq!(record.current_index(), Some(first_move));
    assert_eq!(record.board_size(), 9);
    assert!(record.board.get(Point::new(2, 2)).is_none());
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));

    record.redo();
    assert_eq!(record.get_current_root(), Some(roots[1]));
    assert_eq!(record.board_size(), 19);
    record.redo();
    assert_eq!(record.get_current_root(), Some(roots[1]));
    assert_eq!(record.board.get(Point::new(10, 10)), Some(Color::White));
}

#[test]
fn adding_a_root_is_undoable_and_restores_the_previous_tree_size() {
    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::Black, Point::new(0, 0)))
        .unwrap();
    let first_root = record.get_current_root().unwrap();

    record.add_root(13, "Chinese", "7.5", 2);
    let second_root = record.get_current_root().unwrap();
    assert_ne!(second_root, first_root);
    assert_eq!(record.board_size(), 13);
    assert_eq!(record.get_handicap(), 2);
    assert_eq!(
        record
            .tree
            .get_node(second_root)
            .unwrap()
            .get_first(&Property::KM),
        Some(&"7.5".to_string())
    );

    record.undo();
    assert_eq!(record.get_current_root(), Some(first_root));
    assert_eq!(record.get_roots(), &[first_root]);
    assert_eq!(record.board_size(), 9);
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));

    record.redo();
    assert_eq!(record.get_current_root(), Some(second_root));
    assert_eq!(record.get_roots().len(), 2);
    assert_eq!(record.board_size(), 13);
    assert_eq!(record.get_stones().len(), 2);
}

#[test]
fn deleting_a_branch_is_undoable_and_keeps_an_unrelated_current_node() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd]))";
    let mut record = GoRecord::new(9);
    record.load_sgf(parse(sgf).unwrap());
    let root = record.get_roots()[0];
    let first_node = record.tree.get_children(root)[0];
    let branches = record.tree.get_children(first_node).to_vec();
    let kept_move = record.tree.get_children(branches[0])[0];

    record.go_to_index(kept_move);
    record.delete_subtree(branches[1]).unwrap();
    assert_eq!(record.current_index(), Some(kept_move));
    assert!(record.board.get(Point::new(3, 3)).is_none());
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::Black));

    record.undo();
    assert_eq!(record.current_index(), Some(kept_move));
    assert_eq!(record.board.get(Point::new(3, 3)), None);
    assert_eq!(record.tree.get_children(first_node).len(), 2);

    // 删除包含当前节点的分支时，退到父节点；撤销后回到原节点。
    let current = record.current_index().unwrap();
    let current_branch = branches[0];
    record.delete_subtree(current_branch).unwrap();
    assert_eq!(record.current_index(), Some(first_node));
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(2, 2)), None);

    record.undo();
    assert_eq!(record.current_index(), Some(current));
    assert_eq!(record.board.get(Point::new(2, 2)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(3, 3)), None);
    assert_eq!(record.tree.get_children(first_node).len(), 2);
}

#[test]
fn game_info_is_read_after_high_index_nodes_were_deleted_in_another_tree() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[19]KM[7.5]PB[Alice];B[cc])";
    let mut record = GoRecord::new(9);
    record.load_sgf(parse(sgf).unwrap());
    let first_root = record.get_roots()[0];
    let first_child = record.tree.get_children(first_root)[0];
    let second_root = record.get_roots()[1];
    record.delete_subtree(first_child).unwrap();

    record.switch_to_root(second_root);
    let info = record.get_game_info();
    assert_eq!(info.komi.as_deref(), Some("7.5"));
    assert_eq!(info.black.as_deref(), Some("Alice"));
    assert_eq!(record.board_size(), 19);

    record.undo();
    assert_eq!(record.get_current_root(), Some(first_root));
    assert_eq!(record.board_size(), 9);
    assert_eq!(record.tree.get_children(first_root).len(), 1);
}

#[test]
fn navigating_before_a_second_root_and_looking_up_moves_stay_in_that_tree() {
    let mut record = GoRecord::new(9);
    record.load_sgf(parse("(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc])").unwrap());
    let roots = record.get_roots().to_vec();
    let second_move = record.tree.get_children(roots[1])[0];
    record.switch_to_root(roots[1]);

    record.prev();
    assert_eq!(record.current_index(), None);
    assert_eq!(record.get_current_root(), Some(roots[1]));
    record.next();
    assert_eq!(record.current_index(), Some(roots[1]));
    assert_eq!(record.current_move_number(), 0);

    // 当前在第二棵树时，不应通过坐标找到第一棵树的着法。
    record.go_to_index(second_move);
    assert_eq!(record.find_move_at_point(Point::new(0, 0)), None);
    assert_eq!(
        record.find_move_at_point(Point::new(2, 2)),
        Some(second_move)
    );

    record.go_to_index(record.tree.get_children(roots[0])[0]);
    assert_eq!(record.get_current_root(), Some(roots[0]));
    assert_eq!(record.board.get(Point::new(0, 0)), Some(Color::Black));
}

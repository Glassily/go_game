// ============================================================================
// 多树场景测试
// ============================================================================

use go_game::{Color, GoRecord, Move, Point, Property, export, parse};

#[test]
fn test_record_load_multiple_trees() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();
    assert_eq!(tree.get_roots().len(), 2);

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.get_roots().len(), 2);
}

#[test]
fn test_record_switch_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    assert_eq!(roots.len(), 2);

    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root2);
    assert_eq!(record.current_index(), Some(root2));

    record.switch_to_root(root1);
    assert_eq!(record.current_index(), Some(root1));
}

#[test]
fn test_record_navigation_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root1);
    record.last();
    assert_eq!(record.node_depth(record.current_index().unwrap()), 2);

    record.switch_to_root(root2);
    record.last();
    assert_eq!(record.node_depth(record.current_index().unwrap()), 1);
}

#[test]
fn test_record_add_move_to_second_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root2 = roots[1];

    record.switch_to_root(root2);
    record
        .add_move(Move::new(Color::Black, Point::new(4, 4)))
        .unwrap();

    let preorder: Vec<_> = record.tree.preorder_iter().collect();
    assert_eq!(preorder.len(), 4);
}

#[test]
fn test_record_variation_moves_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root1);
    let moves1 = record.get_variation_moves();
    assert_eq!(moves1.len(), 1);
    assert_eq!(moves1[0].1, Some(Point::new(0, 0)));

    record.switch_to_root(root2);
    let moves2 = record.get_variation_moves();
    assert_eq!(moves2.len(), 1);
    assert_eq!(moves2[0].1, Some(Point::new(1, 1)));
}

#[test]
fn test_record_delete_subtree_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let child_of_root1 = record.tree.get_children(root1)[0];

    let result = record.delete_subtree(child_of_root1);
    assert!(result.is_ok());

    assert_eq!(record.get_roots().len(), 2);
}

#[test]
fn test_record_cannot_delete_root_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    let result1 = record.delete_subtree(root1);
    assert!(result1.is_err());

    let result2 = record.delete_subtree(root2);
    assert!(result2.is_err());
}

#[test]
fn test_record_export_multiple_roots_roundtrip() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let exported = export(&record.tree).unwrap();
    assert_eq!(exported.matches("(;").count(), 2);

    let reparsed = parse(&exported).unwrap();
    assert_eq!(reparsed.get_roots().len(), 2);
}

#[test]
fn test_record_next_from_root_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];

    record.switch_to_root(root1);
    record.first();
    record.next();

    let child = record.tree.get_children(root1)[0];
    assert_eq!(record.current_index(), Some(child));
}

#[test]
fn test_record_prev_from_child_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let child1 = record.tree.get_children(root1)[0];

    record.switch_to_root(root1);
    record.go_to_index(child1);
    record.prev();

    assert_eq!(record.current_index(), Some(root1));
}

#[test]
fn test_record_undo_redo_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9])(;FF[4]SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root2 = roots[1];

    record.switch_to_root(root2);
    record
        .add_move(Move::new(Color::Black, Point::new(4, 4)))
        .unwrap();

    let node_count_before = record.tree.count_lived_nodes();
    record.undo();
    let node_count_after_undo = record.tree.count_lived_nodes();

    assert_eq!(node_count_before - 1, node_count_after_undo);

    record.redo();
    assert_eq!(record.tree.count_lived_nodes(), node_count_before);
}

// ============================================================================
// 多树场景下使用第一个根而不是当前根的 Bug 测试
// ============================================================================

#[test]
fn test_get_handicap_should_use_current_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9]HA[3];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.switch_to_root(record.get_roots()[1]);
    let handicap = record.get_handicap();
    assert_eq!(
        handicap, 3,
        "get_handicap should return handicap of current root"
    );
}

#[test]
fn test_set_root_property_should_use_current_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let root0 = record.get_roots()[0];
    let root1 = record.get_roots()[1];
    record.switch_to_root(root1);

    record.set_root_property(Property::KM, vec!["6.5".to_string()]);

    let root0_km = record
        .tree
        .get_node(root0)
        .and_then(|n| n.get_first(&Property::KM));
    let root1_km = record
        .tree
        .get_node(root1)
        .and_then(|n| n.get_first(&Property::KM));

    assert_eq!(
        root1_km,
        Some(&"6.5".to_string()),
        "KM should be set on current root"
    );
    assert_eq!(root0_km, None, "First root KM should not be modified");
}

#[test]
fn test_mainline_should_use_current_root() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc];W[dd];B[ee])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    record.switch_to_root(roots[1]);

    let mainline = record.mainline();
    assert_eq!(
        mainline.len(),
        4,
        "mainline should follow current tree, not first tree"
    );
}

#[test]
fn test_get_game_info_should_use_current_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9]KM[6.5]PB[AlphaGo];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.switch_to_root(record.get_roots()[1]);

    let info = record.get_game_info();
    assert_eq!(
        info.komi,
        Some("6.5".to_string()),
        "komi should be from current root"
    );
    assert_eq!(
        info.black,
        Some("AlphaGo".to_string()),
        "black player should be from current root"
    );
}

#[test]
fn test_set_game_info_should_use_current_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let root0 = record.get_roots()[0];
    let root1 = record.get_roots()[1];
    record.switch_to_root(root1);

    let mut info = go_game::GameInfo::default();
    info.komi = Some("7.5".to_string());
    info.black = Some("TestPlayer".to_string());

    record.set_game_info(&info).unwrap();

    let root0_kom = record
        .tree
        .get_node(root0)
        .and_then(|n| n.get_first(&Property::KM));
    let root1_kom = record
        .tree
        .get_node(root1)
        .and_then(|n| n.get_first(&Property::KM));

    assert_eq!(
        root1_kom,
        Some(&"7.5".to_string()),
        "KM should be set on current root"
    );
    assert_eq!(root0_kom, None, "First root should not be modified");
}

#[test]
fn test_calculate_next_to_move_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];W[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    record.switch_to_root(roots[1]);

    let next = record.next_to_move();
    assert_eq!(
        next,
        Color::Black,
        "Second tree starts fresh, should be Black's turn"
    );
}

#[test]
fn test_total_moves_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc];W[dd];B[ee];W[ff])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    record.switch_to_root(record.get_roots()[1]);

    let total = record.total_moves();
    assert_eq!(
        total, 4,
        "total_moves should count moves in current tree (4 moves)"
    );
}

#[test]
fn test_record_mainline_with_multiple_roots() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];

    record.switch_to_root(root1);
    let mainline = record.mainline();
    assert_eq!(mainline.len(), 3);
}

#[test]
fn test_switch_to_root_updates_board_state() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc];W[dd];B[ee])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root1);
    record.last();
    assert!(
        record.board.get(Point::new(0, 0)).is_some(),
        "First tree should have black stone at aa"
    );
    assert!(
        record.board.get(Point::new(1, 1)).is_some(),
        "First tree should have white stone at bb"
    );

    record.switch_to_root(root2);
    record.last();
    assert!(
        record.board.get(Point::new(2, 2)).is_some(),
        "Second tree should have black stone at cc"
    );
    assert!(
        record.board.get(Point::new(2, 2)).is_some(),
        "Second tree should have black stone at ee (not white at dd)"
    );
    assert!(
        record.board.get(Point::new(0, 0)).is_none(),
        "Second tree should NOT have stone at aa from first tree"
    );
}

#[test]
fn test_switch_to_root_updates_mainline() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc];W[dd];B[ee];W[ff])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root1);
    let mainline1 = record.mainline();
    assert_eq!(
        mainline1.len(),
        3,
        "First tree mainline should have 3 nodes"
    );

    record.switch_to_root(root2);
    let mainline2 = record.mainline();
    assert_eq!(
        mainline2.len(),
        5,
        "Second tree mainline should have 5 nodes"
    );
}

#[test]
fn test_add_root_switches_to_new_tree() {
    let sgf = "(;FF[4]SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.get_roots().len(), 1);
    let first_root = record.get_roots()[0];

    record.add_root(9, "Japanese", "6.5", 0);

    assert_eq!(
        record.get_roots().len(),
        2,
        "Should now have 2 roots after add_root"
    );
    assert_ne!(
        record.get_current_root(),
        Some(first_root),
        "Should switch to new root after add_root"
    );

    record.last();
    assert!(
        record.board.get(Point::new(0, 0)).is_none(),
        "New empty tree should have no stones"
    );

    record.switch_to_root(first_root);
    record.last();
    assert!(
        record.board.get(Point::new(0, 0)).is_some(),
        "First tree should still have its stone"
    );
}

#[test]
fn test_all_nodes_returns_only_current_tree() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])(;FF[4]SZ[9];B[cc];W[dd])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let roots = record.get_roots();
    let root1 = roots[0];
    let root2 = roots[1];

    record.switch_to_root(root1);
    let nodes1 = record.all_nodes();
    let node_indices1: Vec<usize> = nodes1.iter().map(|(i, _)| *i).collect();
    assert!(node_indices1.contains(&root1), "Should include root1");
    assert!(
        !node_indices1.contains(&root2),
        "Should NOT include root2 from different tree"
    );

    record.switch_to_root(root2);
    let nodes2 = record.all_nodes();
    let node_indices2: Vec<usize> = nodes2.iter().map(|(i, _)| *i).collect();
    assert!(node_indices2.contains(&root2), "Should include root2");
    assert!(
        !node_indices2.contains(&root1),
        "Should NOT include root1 from different tree"
    );
}

#[test]
fn test_all_nodes_after_add_root() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])";
    let tree = parse(sgf).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    let first_root = record.get_roots()[0];
    let nodes_before = record.all_nodes().len();
    assert_eq!(nodes_before, 3, "Should have 3 nodes before add_root");

    record.add_root(9, "Japanese", "6.5", 0);

    let nodes_after = record.all_nodes().len();
    assert_eq!(
        nodes_after, 1,
        "all_nodes should only return current tree's nodes (1 new root)"
    );

    let all_indices: Vec<usize> = record.all_nodes().iter().map(|(i, _)| *i).collect();
    assert!(
        !all_indices.contains(&first_root),
        "Should NOT include first_root from different tree"
    );

    let current_root = record.get_current_root().unwrap();
    assert!(
        all_indices.contains(&current_root),
        "Should include current_root"
    );
}

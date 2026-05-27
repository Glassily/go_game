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

    record.set_game_info(&info);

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

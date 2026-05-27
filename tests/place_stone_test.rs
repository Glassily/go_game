use go_game::{Color, GoRecord, Point, export, parse};

#[test]
fn test_place_multiple_stones_same_node() {
    let mut record = GoRecord::new(9);
    record
        .add_move(go_game::Move::new(Color::Black, Point::new(4, 4)))
        .unwrap();

    record.place_stone(Point::new(2, 2), Color::White);
    record.place_stone(Point::new(3, 3), Color::White);
    record.place_stone(Point::new(5, 5), Color::White);

    let exported = export(&record.tree).unwrap();
    println!("Exported SGF: {}", exported);

    let tree = parse(&exported).unwrap();
    let mut record2 = GoRecord::new(9);
    record2.load_sgf(tree);
    record2.last();

    let stones = record2.get_stones();
    println!("Stones after re-import: {:?}", stones);

    assert_eq!(stones.len(), 3, "Should have 3 stones");
    assert_eq!(stones.get(&Point::new(2, 2)), Some(&Color::White));
    assert_eq!(stones.get(&Point::new(3, 3)), Some(&Color::White));
    assert_eq!(stones.get(&Point::new(5, 5)), Some(&Color::White));
}

#[test]
fn test_place_stone_reuses_setup_node() {
    let mut record = GoRecord::new(9);
    record
        .add_move(go_game::Move::new(Color::Black, Point::new(4, 4)))
        .unwrap();

    let before_count = record.tree.preorder_iter().count();

    record.place_stone(Point::new(2, 2), Color::White);
    let after_first = record.tree.preorder_iter().count();
    println!(
        "Nodes after first stone: {} (created {})",
        after_first,
        after_first - before_count
    );

    record.place_stone(Point::new(3, 3), Color::White);
    let after_second = record.tree.preorder_iter().count();
    println!(
        "Nodes after second stone: {} (created {})",
        after_second,
        after_second - after_first
    );

    record.place_stone(Point::new(5, 5), Color::White);
    let after_third = record.tree.preorder_iter().count();
    println!(
        "Nodes after third stone: {} (created {})",
        after_third,
        after_third - after_second
    );

    assert_eq!(
        after_first - before_count,
        1,
        "First stone should create 1 node"
    );
    assert_eq!(
        after_second - after_first,
        0,
        "Second stone should reuse existing node"
    );
    assert_eq!(
        after_third - after_second,
        0,
        "Third stone should reuse same node"
    );
}

#[test]
fn test_remove_and_place_in_same_node() {
    let mut record = GoRecord::new(9);
    record
        .add_move(go_game::Move::new(Color::Black, Point::new(4, 4)))
        .unwrap();

    record.place_stone(Point::new(2, 2), Color::White);
    record.place_stone(Point::new(3, 3), Color::White);

    let count_before_remove = record.tree.preorder_iter().count();
    record.remove_stone(Point::new(2, 2));
    let count_after_remove = record.tree.preorder_iter().count();

    println!(
        "Count before remove: {}, after: {}",
        count_before_remove, count_after_remove
    );
    assert_eq!(
        count_after_remove - count_before_remove,
        0,
        "Remove should not create new node"
    );

    let stones = record.get_stones();
    assert_eq!(stones.len(), 1);
    assert!(stones.get(&Point::new(2, 2)).is_none());
    assert_eq!(stones.get(&Point::new(3, 3)), Some(&Color::White));
}

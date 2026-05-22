use go_game::{Color, GoRecord, Move, Point, export, parse};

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
fn test_record_handicap_with_ab_and_moves() {
    let sgf_str = "(;FF[4]SZ[9]HA[2]AB[dd][ff];W[ee];B[gg])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.get_handicap(), 2);
    assert_eq!(record.next_to_move(), Color::White);
    record.go_first();
    record.go_next();

    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(5, 5)), Some(Color::Black));
}

#[test]
fn test_record_roundtrip_with_setup() {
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

    record2.go_first();
    record2.go_next();

    assert_eq!(record2.board.get(Point::new(0, 0)), Some(Color::Black));
    record2.go_next();
    assert_eq!(record2.board.get(Point::new(1, 0)), Some(Color::White));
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
fn test_record_comment_preserved() {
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

#[test]
fn test_record_load_sgf_with_handicap() {
    let sgf_str = "(;FF[4]SZ[9]HA[2]AB[dd][ff];W[ee];B[gg])";
    let tree = parse(sgf_str).unwrap();

    let mut record = GoRecord::new(9);
    record.load_sgf(tree);

    assert_eq!(record.get_handicap(), 2);
    assert_eq!(record.next_to_move(), Color::White);

    record.go_first();
    record.go_next();

    assert_eq!(record.board.get(Point::new(3, 3)), Some(Color::Black));
    assert_eq!(record.board.get(Point::new(5, 5)), Some(Color::Black));
}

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

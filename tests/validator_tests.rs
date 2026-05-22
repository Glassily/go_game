//! SGF 验证器测试
//!
//! 测试覆盖：
//! - 基础验证（合法着法、非法着法）
//! - 棋盘大小验证
//! - 坐标越界检测
//! - 劫（Ko）规则
//! - 禁止自杀着
//! - 落子顺序验证

use go_game::{parse, validate, validate_with_strict};

/// 测试合法棋谱的基本验证
#[test]
fn test_validator_basic() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])";
    let res = validate(&parse(sgf).unwrap());
    assert!(res.is_valid());
}

#[test]
fn test_validate_invalid_board_size() {
    let sgf = "(;SZ[100])";
    let t = parse(sgf).unwrap();
    let vr = validate(&t);
    assert!(!vr.is_valid());
    assert!(
        vr.errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::InvalidBoardSize { .. }))
    );
}

#[test]
fn test_nonstandard_board_size_warning() {
    let sgf = "(;SZ[12])";
    let t = parse(sgf).unwrap();
    let vr = validate(&t);
    assert!(vr.has_warnings());
    assert!(
        vr.warnings
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::NonStandardBoardSize { .. }))
    );
}

#[test]
fn test_coordinate_out_of_bounds() {
    let sgf = "(;SZ[9];B[tt])";
    let t = parse(sgf).unwrap();
    let vr = validate(&t);
    assert!(!vr.is_valid());
    assert!(
        vr.errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::InvalidPropertyValue { .. }))
    );
}

#[test]
fn test_turn_order_violation() {
    let sgf = "(;FF[4]SZ[9];B[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

#[test]
fn test_point_occupied_by_setup() {
    let sgf = "(;SZ[9]AB[dd];B[dd])";
    let t = parse(sgf).unwrap();
    let vr = validate(&t);
    assert!(!vr.is_valid());
    assert!(
        vr.errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::PointOccupied { .. }))
    );
}

#[test]
fn test_double_pass_without_result() {
    let sgf = "(;SZ[9];B[];W[] )";
    let t = parse(sgf).unwrap();
    let vr = validate(&t);
    assert!(!vr.is_valid());
    assert!(
        vr.errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::DoublePassWithoutResult { .. }))
    );
}

#[test]
fn test_validator_detects_simple_ko_violation() {
    let sgf = "(;FF[4]SZ[5]AW[bb]AB[ab][ba][cb];B[bc];W[bb])";
    let tree = parse(sgf).expect("parse sgf");
    let res = validate(&tree);
    assert!(
        !res.is_valid(),
        "Validator should flag illegal ko recapture"
    );
}

#[test]
fn test_validator_rejects_suicide() {
    let sgf = "(;FF[4]SZ[5]AB[ab][ba][cb][bc];W[bb])";
    let tree = parse(sgf).expect("parse sgf");
    let res = validate(&tree);
    assert!(
        !res.is_valid(),
        "Validator should reject suicide moves by default"
    );
}

#[test]
fn test_unknown_property_strict_warning() {
    let sgf = "(;SZ[9];X[aa])";
    let t = parse(sgf).unwrap();
    let vr = validate_with_strict(&t);
    assert!(vr.has_warnings());
    assert!(
        vr.warnings
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::UnknownProperty { .. }))
    );
}

#[test]
fn test_setup_overwrites_existing_stone() {
    let sgf = "(;FF[4]SZ[9]AB[dd];AB[dd];W[ee])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(
        !res.is_valid(),
        "AB should not overwrite existing stones from earlier AB"
    );
}

#[test]
fn test_handicap_first_move_must_be_white() {
    let sgf = "(;FF[4]SZ[9]HA[2]AB[dd][ff];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid(), "First move after handicap must be white");
}

#[test]
fn test_handicap_first_move_white_is_valid() {
    let sgf = "(;FF[4]SZ[9]HA[2]AB[dd][ff];W[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(
        res.is_valid(),
        "First move after handicap being white should be valid"
    );
}

#[test]
fn test_pl_property_white_first() {
    let sgf = "(;FF[4]SZ[9]PL[W];W[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid(), "PL[W] should allow white to move first");
}

#[test]
fn test_pl_property_black_first() {
    let sgf = "(;FF[4]SZ[9]PL[B];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid(), "PL[B] should allow black to move first");
}

#[test]
fn test_pl_property_violates_turn_order() {
    let sgf = "(;FF[4]SZ[9]PL[W];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid(), "PL[W] followed by B should be an error");
}

#[test]
fn test_ae_removes_stone() {
    let sgf = "(;FF[4]SZ[9]AB[aa];AE[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid(), "AE should be able to remove placed stones");
}

#[test]
fn test_komi_validation_valid() {
    let sgf = "(;FF[4]SZ[9]KM[6.5];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid(), "Valid komi value should pass");
}

#[test]
fn test_komi_validation_invalid() {
    let sgf = "(;FF[4]SZ[9]KM[invalid];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid(), "Invalid komi value should fail validation");
}

#[test]
fn test_komi_validation_out_of_range() {
    let sgf = "(;FF[4]SZ[9]KM[200];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(
        !res.is_valid(),
        "Komi value out of reasonable range should fail"
    );
}

#[test]
fn test_aw_and_ab_same_point() {
    let sgf = "(;FF[4]SZ[9]AB[aa]AW[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(
        !res.is_valid(),
        "Same point in AB and AW should be an error"
    );
}

#[test]
fn test_duplicate_property_warning() {
    let sgf = "(;FF[4]SZ[9];B[aa];B[bb];B[cc])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid(), "Duplicate B properties should be flagged");
}

#[test]
fn test_valid_handicap_9() {
    let sgf = "(;FF[4]SZ[19]HA[9]AB[dd][pd][pp][dp][jj][dj][pj][jp][jn];W[ee])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(
        res.is_valid(),
        "9 stone handicap with white first should be valid"
    );
}

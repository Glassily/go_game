//! SGF 解析和验证 Bug 测试
//!
//! 测试代码中发现的潜在bug

use go_game::{export, parse, validate, validate_with_strict};

#[test]
fn test_multiple_trees_in_collection() {
    let sgf = "(;SZ[9];B[aa])(;SZ[9];W[bb])";
    let result = parse(sgf);
    assert!(
        result.is_ok(),
        "Parser should handle multiple trees in collection"
    );

    let tree = result.unwrap();
    assert!(tree.get_root().is_some(), "Should have at least one root");
}

#[test]
fn test_carriage_return_escape() {
    let sgf = "(;FF[4]SZ[9]C[line1\r\nline2])";
    let result = parse(sgf);
    assert!(result.is_ok(), "Parser should handle \\r escape");
}

#[test]
fn test_empty_input() {
    let result = parse("");
    assert!(
        result.is_err(),
        "Empty input should return error, not empty tree"
    );
}

#[test]
fn test_whitespace_only_input() {
    let result = parse("   \n\t  ");
    assert!(result.is_err(), "Whitespace-only input should return error");
}

#[test]
fn test_setup_conflict_in_child_node() {
    let sgf = "(;FF[4]SZ[9];AB[aa];AB[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "Duplicate AB in child node should be flagged"
    );
}

#[test]
fn test_ab_aw_conflict_in_child_node() {
    let sgf = "(;FF[4]SZ[9];AB[aa];AW[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "AW overwriting AB in child node should be flagged"
    );
}

#[test]
fn test_ae_after_ab() {
    let sgf = "(;FF[4]SZ[9]AB[aa];AE[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "AE removing stone placed by AB in previous node should be valid"
    );
}

#[test]
fn test_turn_order_in_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd];B[ee]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "Turn order should be maintained correctly in variations"
    );
}

#[test]
fn test_ko_state_in_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb](;B[cc])(;B[dd]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "Variations should be validated independently"
    );
}

#[test]
fn test_pass_ko_interaction() {
    let sgf = "(;FF[4]SZ[5];B[aa];W[];B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid(), "Pass should clear ko point");
}

#[test]
fn test_branch_board_state_isolation() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "Variations should be validated against isolated board states"
    );
}

#[test]
fn test_setup_and_move_on_same_point() {
    let sgf = "(;FF[4]SZ[9]AB[aa];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "Move on point occupied by AB should fail"
    );
}

#[test]
fn test_nested_setup_conflicts() {
    let sgf = "(;FF[4]SZ[9];AB[aa];W[bb](;AB[aa])(;AW[aa]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "AB/AW conflicts in nested variations should be detected"
    );
}

#[test]
fn test_illegal_ko_capture_in_variation() {
    let sgf = "(;FF[4]SZ[5]AB[bb][bc][cb];B[bd];W[bb];B[cc](;W[bc])(;W[bc]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "Illegal ko recapture in variation should be detected"
    );
}

#[test]
fn test_export_preserves_variation_structure() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd];B[ee]))";
    let tree = parse(sgf).unwrap();
    let exported = export(&tree);
    let reparsed = parse(&exported).unwrap();

    let root_idx = tree.get_root().unwrap();
    let re_root_idx = reparsed.get_root().unwrap();

    let tree_variations = tree.get_children(root_idx);
    let reparsed_variations = reparsed.get_children(re_root_idx);

    assert_eq!(
        tree_variations.len(),
        reparsed_variations.len(),
        "Exported SGF should preserve variation count"
    );
}

#[test]
fn test_large_board_coordinate_handling() {
    let sgf = "(;FF[4]SZ[19];B[aa];W[ss])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "Standard 19x19 board coordinates should work"
    );
}

#[test]
fn test_strict_mode_unknown_property() {
    let sgf = "(;FF[4]SZ[9];XX[yy])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(
        result.has_warnings(),
        "Unknown property should be flagged in strict mode"
    );
}

#[test]
fn test_duplicate_property_values_in_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;B[bb];W[cc])(;B[dd];B[ee]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "Duplicate B properties should be flagged"
    );
}

#[test]
fn test_handicap_with_proper_pl() {
    let sgf = "(;FF[4]SZ[9]HA[2]AB[dd][ff]PL[W];W[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid(), "Handicap with PL[W] should be valid");
}

#[test]
fn test_escape_sequence_edge_cases() {
    let sgf = r#"(;FF[4]SZ[9]C[backslash:\\ and bracket:\]])"#;
    let tree = parse(sgf).unwrap();
    assert!(tree.get_root().is_some());

    let root_idx = tree.get_root().unwrap();
    let node = tree.get_node(root_idx).unwrap();
    let comment = node.get_first(go_game::Property::C).unwrap();
    assert!(
        comment.contains("\\"),
        "Escaped backslash should be preserved"
    );
    assert!(comment.contains("]"), "Escaped bracket should be preserved");
}

#[test]
fn test_setup_and_move_mixed_in_same_node() {
    let sgf = "(;FF[4]SZ[9];B[aa]AB[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "B and AB in same node should be invalid"
    );
    assert!(
        result
            .errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::SetupAndMoveMixed { .. })),
        "Should report SetupAndMoveMixed error"
    );
}

#[test]
fn test_setup_and_move_mixed_with_w() {
    let sgf = "(;FF[4]SZ[9];AW[aa]W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "AW and W in same node should be invalid"
    );
}

#[test]
fn test_setup_and_move_mixed_with_ae() {
    let sgf = "(;FF[4]SZ[9];AE[aa]B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "AE and B in same node should be invalid"
    );
}

#[test]
fn test_pure_setup_node_is_valid() {
    let sgf = "(;FF[4]SZ[9];AB[aa]AW[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid(), "Pure setup nodes should be valid");
}

#[test]
fn test_pure_move_node_is_valid() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid(), "Pure move nodes should be valid");
}

#[test]
fn test_setup_in_root_mixed_with_move() {
    let sgf = "(;FF[4]SZ[9]AB[aa]B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(
        !result.is_valid(),
        "Setup and move in root node should be invalid"
    );
}

#[test]
fn test_strict_mode_root_missing_ff() {
    let sgf = "(;SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(
        result.has_warnings(),
        "Strict mode should warn about missing FF"
    );
    assert!(
        result.warnings.iter().any(|e| matches!(
            e,
            go_game::ValidationError::RootMissingProperty { prop, .. } if prop == "FF"
        )),
        "Should warn about missing FF"
    );
}

#[test]
fn test_strict_mode_root_missing_sz() {
    let sgf = "(;FF[4];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(
        result.has_warnings(),
        "Strict mode should warn about missing SZ"
    );
    assert!(
        result.warnings.iter().any(|e| matches!(
            e,
            go_game::ValidationError::RootMissingProperty { prop, .. } if prop == "SZ"
        )),
        "Should warn about missing SZ"
    );
}

#[test]
fn test_strict_mode_root_contains_move() {
    let sgf = "(;FF[4]SZ[9]B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(
        result.has_warnings(),
        "Strict mode should warn about move in root"
    );
    assert!(
        result
            .warnings
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::RootContainsMove { .. })),
        "Should warn about root containing move"
    );
}

#[test]
fn test_strict_mode_valid_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(
        result.is_valid(),
        "Valid root should pass strict validation"
    );
    assert!(!result.has_warnings(), "Valid root should have no warnings");
}

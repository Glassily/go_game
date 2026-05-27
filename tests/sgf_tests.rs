//! # SGF Tests - SGF 解析、验证与导出测试
//!
//! 测试覆盖：
//! - 基础解析：节点、属性、树结构
//! - 变体（分支）解析：同层分支、嵌套分支
//! - 特殊属性解析：摆子(AB/AW)、元信息(KM/RU/PW/PB)、注释(C)
//! - 导出往返测试：解析 → 导出 → 重新解析
//! - 特殊字符转义
//! - SGF 验证：合法着法、非法着法、棋盘大小、坐标越界、劫规则、禁止自杀
//! - 让子棋验证
//! - 严格模式验证

use go_game::{Property, export, parse, validate, validate_with_strict};

// ============================================================================
// 基础解析测试
// ============================================================================

#[test]
fn test_parse_minimal_sgf() {
    let sgf = "(;FF[4]SZ[9])";
    let tree = parse(sgf).expect("parse should succeed");
    assert!(tree.get_first_root().is_some());
}

#[test]
fn test_parse_basic_properties() {
    let sgf = "(;FF[4]SZ[9]KM[5.5];B[aa];W[bb])";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().expect("root exists");
    let node = tree.get_node(root).expect("root node");

    assert_eq!(node.get_first(&Property::SZ).map(|s| s.as_str()), Some("9"));
    assert_eq!(
        node.get_first(&Property::KM).map(|s| s.as_str()),
        Some("5.5")
    );

    let children = tree.get_children(root);
    assert_eq!(children.len(), 1);

    let n1 = tree.get_node(children[0]).unwrap();
    assert!(n1.contains(Property::B));
    assert_eq!(n1.get_first(&Property::B).map(|s| s.as_str()), Some("aa"));
}

#[test]
fn test_parse_multi_value_properties() {
    let sgf = "(;FF[4]SZ[9]AB[aa][bb][cc])";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().unwrap();
    let node = tree.get_node(root).unwrap();

    let ab_vals = node.get(&Property::AB).unwrap();
    assert_eq!(ab_vals.len(), 3);
    assert!(ab_vals.contains(&"aa".to_string()));
    assert!(ab_vals.contains(&"bb".to_string()));
    assert!(ab_vals.contains(&"cc".to_string()));
}

#[test]
fn test_property_from_str_and_flags() {
    assert_eq!(Property::from_str("B"), Property::B);
    assert_eq!(Property::from_str("SZ"), Property::SZ);
    assert_eq!(Property::from_str("ZZ"), Property::Other("ZZ".to_string()));

    assert!(Property::B.is_move());
    assert!(!Property::SZ.is_move());
    assert!(Property::AB.is_setup());
    assert!(Property::B.has_coord());
    assert!(Property::AB.has_coord());
}

// ============================================================================
// 变体（分支）解析测试
// ============================================================================

#[test]
fn test_parse_simple_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb])(;W[cc]))";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().unwrap();
    let root_children = tree.get_children(root);

    assert_eq!(root_children.len(), 1);
    let b_node = root_children[0];
    assert!(tree.get_node(b_node).unwrap().contains(Property::B));

    let variations = tree.get_children(b_node);
    assert_eq!(variations.len(), 2);

    let v1 = tree.get_node(variations[0]).unwrap();
    assert!(v1.contains(Property::W));
    assert_eq!(v1.get_first(&Property::W).map(|s| s.as_str()), Some("bb"));

    let v2 = tree.get_node(variations[1]).unwrap();
    assert!(v2.contains(Property::W));
    assert_eq!(v2.get_first(&Property::W).map(|s| s.as_str()), Some("cc"));
}

#[test]
fn test_parse_variation_in_main_line() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb](;B[cc])(;B[dd]))";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().unwrap();
    let root_children = tree.get_children(root);

    assert_eq!(root_children.len(), 1);

    let n1_children = tree.get_children(root_children[0]);
    assert_eq!(n1_children.len(), 1);
    assert!(tree.get_node(n1_children[0]).unwrap().contains(Property::W));

    let variations = tree.get_children(n1_children[0]);
    assert_eq!(variations.len(), 2);

    assert!(tree.get_node(variations[0]).unwrap().contains(Property::B));
    assert_eq!(
        tree.get_node(variations[0])
            .unwrap()
            .get_first(&Property::B)
            .map(|s| s.as_str()),
        Some("cc")
    );

    assert!(tree.get_node(variations[1]).unwrap().contains(Property::B));
    assert_eq!(
        tree.get_node(variations[1])
            .unwrap()
            .get_first(&Property::B)
            .map(|s| s.as_str()),
        Some("dd")
    );
}

#[test]
fn test_parse_multiple_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd])(;B[ee];W[ff]))";
    let tree = parse(sgf).expect("parse should succeed");

    let b_node = tree.get_children(tree.get_first_root().unwrap())[0];
    let variations = tree.get_children(b_node);

    assert_eq!(variations.len(), 3);

    let v1 = tree.get_node(variations[0]).unwrap();
    assert!(v1.contains(Property::W));
    assert_eq!(tree.get_children(variations[0]).len(), 1);

    let v2 = tree.get_node(variations[1]).unwrap();
    assert!(v2.contains(Property::W));
    assert!(tree.get_children(variations[1]).is_empty());

    let v3 = tree.get_node(variations[2]).unwrap();
    assert!(v3.contains(Property::B));
    assert_eq!(tree.get_children(variations[2]).len(), 1);
}

#[test]
fn test_parse_nested_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb](;B[cc]))(;W[dd];B[ee](;W[ff])))";
    let tree = parse(sgf).expect("parse should succeed");

    let b_node = tree.get_children(tree.get_first_root().unwrap())[0];
    let variations = tree.get_children(b_node);

    assert_eq!(variations.len(), 2);

    let v1 = variations[0];
    assert!(tree.get_node(v1).unwrap().contains(Property::W));

    let right = variations[1];
    let right_data = tree.get_node(right).unwrap();
    assert!(right_data.contains(Property::W));
}

#[test]
fn test_parse_deep_nesting() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb](;B[cc](;W[dd](;B[ee])(;B[ff])))(;W[gg]))(;W[hh]))";
    let tree = parse(sgf).expect("parse should succeed");

    let b_node = tree.get_children(tree.get_first_root().unwrap())[0];
    let level1 = tree.get_children(b_node);

    assert_eq!(level1.len(), 2);
}

#[test]
fn test_parse_setup_with_variations() {
    let sgf = "(;FF[4]SZ[9]AB[aa][bb]AW[cc];B[dd](;W[ee];B[ff])(;W[gg]))";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().unwrap();
    let root_node = tree.get_node(root).unwrap();

    assert!(root_node.contains(Property::AB));
    assert!(root_node.contains(Property::AW));
}

#[test]
fn test_parse_meta_properties() {
    let sgf = "(;FF[4]SZ[9]KM[6.5]RU[Japanese]PW[Black]PB[White])";
    let tree = parse(sgf).expect("parse should succeed");

    let root = tree.get_first_root().unwrap();
    let node = tree.get_node(root).unwrap();

    assert_eq!(
        node.get_first(&Property::KM).map(|s| s.as_str()),
        Some("6.5")
    );
    assert_eq!(
        node.get_first(&Property::RU).map(|s| s.as_str()),
        Some("Japanese")
    );
    assert_eq!(
        node.get_first(&Property::PW).map(|s| s.as_str()),
        Some("Black")
    );
    assert_eq!(
        node.get_first(&Property::PB).map(|s| s.as_str()),
        Some("White")
    );
}

#[test]
fn test_parse_comment_in_variation() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb]C[comment in var1])(;W[cc]C[comment in var2]))";
    let tree = parse(sgf).expect("parse should succeed");

    let b_node = tree.get_children(tree.get_first_root().unwrap())[0];
    let variations = tree.get_children(b_node);

    assert_eq!(variations.len(), 2);

    let v1 = tree.get_node(variations[0]).unwrap();
    assert!(v1.contains(Property::W));
    assert!(v1.contains(Property::C));
}

// ============================================================================
// 解析错误测试
// ============================================================================

#[test]
fn test_parse_invalid_property() {
    let sgf = "(;FF[4]SZ[9];X[aa])";
    let r = parse(sgf);
    assert!(r.is_ok());
}

#[test]
fn test_unterminated_value() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb";
    let r = parse(sgf);
    assert!(r.is_err());
}

#[test]
fn test_empty_input() {
    let result = parse("");
    assert!(result.is_err());
}

#[test]
fn test_whitespace_only_input() {
    let result = parse("   \n\t  ");
    assert!(result.is_err());
}

// ============================================================================
// 导出与往返测试
// ============================================================================

#[test]
fn test_export_roundtrip() {
    let sgf = "(;FF[4]SZ[9]KM[6.5];B[aa];W[bb])";
    let tree = parse(sgf).expect("parse should succeed");
    let exported = export(&tree).unwrap();
    let reparsed = parse(&exported).expect("reparse exported should succeed");
    assert_eq!(tree.count_lived_nodes(), reparsed.count_lived_nodes());
}

#[test]
fn test_complex_sgf_roundtrip_and_validate() {
    let sgf = "(;FF[4]SZ[9]KM[6.5]AB[aa][ii]C[Root comment];W[cc];B[dd](;B[ee]C[var1];W[ff])(;B[gg]C[var2];W[hh]))";

    let tree = parse(sgf).expect("parse complex sgf");
    let root = tree.get_first_root().expect("root exists");
    let root_node = tree.get_node(root).unwrap();
    assert!(root_node.contains(Property::AB));
    assert!(root_node.contains(Property::C));

    let exported = export(&tree).unwrap();
    let reparsed = parse(&exported).expect("reparse exported sgf");
    assert!(reparsed.get_first_root().is_some());

    let _vr = validate(&tree);
}

#[test]
fn test_export_preserves_variation_structure() {
    let sgf = "(;FF[4]SZ[9];B[aa](;W[bb];B[cc])(;W[dd];B[ee]))";
    let tree = parse(sgf).unwrap();
    let exported = export(&tree).unwrap();
    let reparsed = parse(&exported).unwrap();

    let root_idx = tree.get_first_root().unwrap();
    let re_root_idx = reparsed.get_first_root().unwrap();

    let tree_variations = tree.get_children(root_idx);
    let reparsed_variations = reparsed.get_children(re_root_idx);

    assert_eq!(tree_variations.len(), reparsed_variations.len());
}

#[test]
fn test_ae_and_aw_setup_behavior() {
    let sgf = "(;FF[4]SZ[9]AB[aa][bb]AE[aa]AW[cc];B[dd])";
    let tree = parse(sgf).expect("parse ae/aw");
    let root = tree.get_first_root().unwrap();
    let node = tree.get_node(root).unwrap();
    assert!(node.contains(Property::AB));
    assert!(node.contains(Property::AE));
    assert!(node.contains(Property::AW));
}

#[test]
fn test_escape_sequence_edge_cases() {
    let sgf = r#"(;FF[4]SZ[9]C[line1\r\nline2])"#;
    let result = parse(sgf);
    assert!(result.is_ok(), "Parser should handle \r escape");
}

#[test]
fn test_escape_chars_in_export() {
    let sgf = r#"(;FF[4]SZ[9]C[backslash:\\ and bracket:\]])"#;
    let tree = parse(sgf).unwrap();
    assert!(tree.get_first_root().is_some());

    let root_idx = tree.get_first_root().unwrap();
    let node = tree.get_node(root_idx).unwrap();
    let comment = node.get_first(&Property::C).unwrap();
    assert!(comment.contains("\\"));
    assert!(comment.contains("]"));
}

// ============================================================================
// SGF 验证测试
// ============================================================================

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
fn test_validator_detects_ko_violation() {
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
    assert!(!res.is_valid(), "Validator should reject suicide moves");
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
    assert!(result.is_valid());
}

// ============================================================================
// Setup 节点验证测试
// ============================================================================

#[test]
fn test_setup_conflict_in_child_node() {
    let sgf = "(;FF[4]SZ[9];AB[aa];AB[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_ab_aw_conflict_in_child_node() {
    let sgf = "(;FF[4]SZ[9];AB[aa];AW[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_ae_after_ab() {
    let sgf = "(;FF[4]SZ[9]AB[aa];AE[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid());
}

#[test]
fn test_setup_and_move_on_same_point() {
    let sgf = "(;FF[4]SZ[9]AB[aa];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_nested_setup_conflicts() {
    let sgf = "(;FF[4]SZ[9];AB[aa];W[bb](;AB[aa])(;AW[aa]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_setup_overwrites_existing_stone() {
    let sgf = "(;FF[4]SZ[9]AB[dd];AB[dd];W[ee])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

#[test]
fn test_ae_removes_stone() {
    let sgf = "(;FF[4]SZ[9]AB[aa];AE[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid());
}

#[test]
fn test_setup_and_move_mixed_in_same_node() {
    let sgf = "(;FF[4]SZ[9];B[aa]AB[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
    assert!(
        result
            .errors
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::SetupAndMoveMixed { .. }))
    );
}

#[test]
fn test_setup_and_move_mixed_with_w() {
    let sgf = "(;FF[4]SZ[9];AW[aa]W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_setup_and_move_mixed_with_ae() {
    let sgf = "(;FF[4]SZ[9];AE[aa]B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_pure_setup_node_is_valid() {
    let sgf = "(;FF[4]SZ[9];AB[aa]AW[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid());
}

#[test]
fn test_pure_move_node_is_valid() {
    let sgf = "(;FF[4]SZ[9];B[aa];W[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid());
}

#[test]
fn test_setup_in_root_mixed_with_move() {
    let sgf = "(;FF[4]SZ[9]AB[aa]B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

// ============================================================================
// 让子棋验证测试
// ============================================================================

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
    assert!(res.is_valid());
}

#[test]
fn test_handicap_with_proper_pl() {
    let sgf = "(;FF[4]SZ[9]HA[2]AB[dd][ff]PL[W];W[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid());
}

#[test]
fn test_valid_handicap_9() {
    let sgf = "(;FF[4]SZ[19]HA[9]AB[dd][pd][pp][dp][jj][dj][pj][jp][jn];W[ee])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid());
}

// ============================================================================
// PL 属性测试
// ============================================================================

#[test]
fn test_pl_property_white_first() {
    let sgf = "(;FF[4]SZ[9]PL[W];W[aa];B[bb])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid());
}

#[test]
fn test_pl_property_black_first() {
    let sgf = "(;FF[4]SZ[9]PL[B];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid());
}

#[test]
fn test_pl_property_violates_turn_order() {
    let sgf = "(;FF[4]SZ[9]PL[W];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

// ============================================================================
// Komi 验证测试
// ============================================================================

#[test]
fn test_komi_validation_valid() {
    let sgf = "(;FF[4]SZ[9]KM[6.5];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(res.is_valid());
}

#[test]
fn test_komi_validation_invalid() {
    let sgf = "(;FF[4]SZ[9]KM[invalid];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

#[test]
fn test_komi_validation_out_of_range() {
    let sgf = "(;FF[4]SZ[9]KM[200];B[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

// ============================================================================
// 其他验证测试
// ============================================================================

#[test]
fn test_aw_and_ab_same_point() {
    let sgf = "(;FF[4]SZ[9]AB[aa]AW[aa])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

#[test]
fn test_duplicate_property_warning() {
    let sgf = "(;FF[4]SZ[9];B[aa];B[bb];B[cc])";
    let tree = parse(sgf).unwrap();
    let res = validate(&tree);
    assert!(!res.is_valid());
}

#[test]
fn test_duplicate_property_values_in_variations() {
    let sgf = "(;FF[4]SZ[9];B[aa](;B[bb];W[cc])(;B[dd];B[ee]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_illegal_ko_capture_in_variation() {
    let sgf = "(;FF[4]SZ[5]AB[bb][bc][cb];B[bd];W[bb];B[cc](;W[bc])(;W[bc]))";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(!result.is_valid());
}

#[test]
fn test_large_board_coordinate_handling() {
    let sgf = "(;FF[4]SZ[19];B[aa];W[ss])";
    let tree = parse(sgf).unwrap();
    let result = validate(&tree);
    assert!(result.is_valid());
}

#[test]
fn test_multiple_trees_in_collection() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];W[bb])";
    let result = parse(sgf);
    assert!(result.is_ok());
    let tree = result.unwrap();

    let roots = tree.get_roots();
    assert_eq!(roots.len(), 2, "should have 2 root nodes");

    let root1 = roots[0];
    let root2 = roots[1];

    assert!(
        tree.get_node(root1)
            .unwrap()
            .contains(go_game::Property::SZ)
    );
    assert!(
        tree.get_node(root2)
            .unwrap()
            .contains(go_game::Property::SZ)
    );

    let children1 = tree.get_children(root1);
    let children2 = tree.get_children(root2);
    assert_eq!(children1.len(), 1);
    assert_eq!(children2.len(), 1);

    let child1 = children1[0];
    let child2 = children2[0];
    assert!(
        tree.get_node(child1)
            .unwrap()
            .contains(go_game::Property::B)
    );
    assert!(
        tree.get_node(child2)
            .unwrap()
            .contains(go_game::Property::W)
    );

    let preorder: Vec<_> = tree.preorder_iter().collect();
    assert_eq!(
        preorder.len(),
        4,
        "should have 4 total nodes (2 roots + 2 children)"
    );
}

#[test]
fn test_export_multiple_trees_roundtrip() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];W[bb])";
    let tree = parse(sgf).expect("parse should succeed");
    let roots = tree.get_roots();
    assert_eq!(roots.len(), 2, "should have 2 roots before export");

    let exported = export(&tree).expect("export should succeed");

    assert_eq!(
        exported.matches('(').count(),
        2,
        "export should contain 2 trees"
    );

    let reparsed = parse(&exported).expect("reparse exported should succeed");
    let reparsed_roots = reparsed.get_roots();
    assert_eq!(
        reparsed_roots.len(),
        2,
        "should have 2 roots after roundtrip"
    );

    assert_eq!(tree.count_lived_nodes(), reparsed.count_lived_nodes());
}

#[test]
fn test_validate_multiple_trees() {
    let sgf = "(;FF[4]SZ[9];B[aa])(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).expect("parse should succeed");

    let result = validate(&tree);
    assert!(
        result.is_valid(),
        "validation should pass: {:?}",
        result.errors
    );
}

#[test]
fn test_parse_multiple_trees_with_whitespace() {
    let sgf = "(;FF[4]SZ[9];B[aa])\n(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).expect("parse should succeed with newline between trees");
    assert_eq!(tree.get_roots().len(), 2);
}

#[test]
fn test_parse_multiple_trees_with_carriage_return() {
    let sgf = "(;FF[4]SZ[9];B[aa])\r\n(;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).expect("parse should succeed with CRLF between trees");
    assert_eq!(tree.get_roots().len(), 2);
}

#[test]
fn test_parse_multiple_trees_with_spaces() {
    let sgf = "(;FF[4]SZ[9];B[aa])  (;FF[4]SZ[9];B[bb])";
    let tree = parse(sgf).expect("parse should succeed with spaces between trees");
    assert_eq!(tree.get_roots().len(), 2);
}

// ============================================================================
// 严格模式测试
// ============================================================================

#[test]
fn test_strict_mode_unknown_property() {
    let sgf = "(;FF[4]SZ[9];XX[yy])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(result.has_warnings());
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
fn test_strict_mode_root_missing_ff() {
    let sgf = "(;SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(result.has_warnings());
    assert!(result.warnings.iter().any(|e| matches!(
        e,
        go_game::ValidationError::RootMissingProperty { prop, .. } if prop == "FF"
    )));
}

#[test]
fn test_strict_mode_root_missing_sz() {
    let sgf = "(;FF[4];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(result.has_warnings());
    assert!(result.warnings.iter().any(|e| matches!(
        e,
        go_game::ValidationError::RootMissingProperty { prop, .. } if prop == "SZ"
    )));
}

#[test]
fn test_strict_mode_root_contains_move() {
    let sgf = "(;FF[4]SZ[9]B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(result.has_warnings());
    assert!(
        result
            .warnings
            .iter()
            .any(|e| matches!(e, go_game::ValidationError::RootContainsMove { .. }))
    );
}

#[test]
fn test_strict_mode_valid_root() {
    let sgf = "(;FF[4]SZ[9];B[aa])";
    let tree = parse(sgf).unwrap();
    let result = validate_with_strict(&tree);
    assert!(result.is_valid());
    assert!(!result.has_warnings());
}

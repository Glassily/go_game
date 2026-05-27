//! GameTree 数据结构测试
//!
//! 测试覆盖：
//! - 节点添加与属性存储
//! - 前序遍历（preorder_iter）
//! - 广度优先遍历（bfs_iter）

use go_game::GameTree;
use go_game::Property;
use std::collections::HashMap;

#[test]
fn test_tree_add_and_iter() {
    let mut t = GameTree::new();
    let mut data = HashMap::new();
    data.insert(Property::SZ, vec!["9".into()]);
    let root = t.add_node(None, data).expect("add root");
    assert_eq!(t.get_first_root(), Some(root));

    let mut d2 = HashMap::new();
    d2.insert(Property::B, vec!["aa".into()]);
    let c1 = t.add_node(Some(root), d2).expect("add child");
    assert_eq!(t.get_children(root).len(), 1);

    let mut it = t.preorder_iter();
    let first = it.next().unwrap();
    let second = it.next().unwrap();
    assert_eq!(first, root);
    assert_eq!(second, c1);
}

#[test]
fn test_bfs_iter() {
    let mut t = GameTree::new();
    let mut root_props = HashMap::new();
    root_props.insert(Property::SZ, vec!["9".into()]);
    let root = t.add_node(None, root_props).unwrap();

    let mut a = HashMap::new();
    a.insert(Property::B, vec!["aa".into()]);
    let a_idx = t.add_node(Some(root), a).unwrap();

    let mut b = HashMap::new();
    b.insert(Property::W, vec!["bb".into()]);
    let b_idx = t.add_node(Some(root), b).unwrap();

    let mut it = t.bfs_iter();
    assert_eq!(it.next().unwrap(), root);
    let next1 = it.next().unwrap();
    let next2 = it.next().unwrap();
    assert!((next1 == a_idx && next2 == b_idx) || (next1 == b_idx && next2 == a_idx));
}

#[test]
fn test_multiple_roots() {
    let mut t = GameTree::new();

    let mut data1 = HashMap::new();
    data1.insert(Property::SZ, vec!["9".into()]);
    let root1 = t.add_node(None, data1).expect("add first root");
    assert_eq!(t.get_first_root(), Some(root1));

    let mut data2 = HashMap::new();
    data2.insert(Property::SZ, vec!["13".into()]);
    let root2 = t.add_node(None, data2).expect("add second root");

    assert_ne!(root1, root2, "roots should be different nodes");

    let roots = t.get_roots();
    assert_eq!(roots.len(), 2);
    assert!(roots.contains(&root1));
    assert!(roots.contains(&root2));

    let mut it = t.preorder_iter();
    let first = it.next().unwrap();
    let second = it.next().unwrap();
    assert_eq!(first, root1);
    assert_eq!(second, root2);

    let mut bfs = t.bfs_iter();
    assert_eq!(bfs.next().unwrap(), root1);
    assert_eq!(bfs.next().unwrap(), root2);
}

#[test]
fn test_root_with_children_and_multiple_roots() {
    let mut t = GameTree::new();

    let mut root1_data = HashMap::new();
    root1_data.insert(Property::SZ, vec!["9".into()]);
    let root1 = t.add_node(None, root1_data).expect("add root1");

    let mut root2_data = HashMap::new();
    root2_data.insert(Property::SZ, vec!["13".into()]);
    let root2 = t.add_node(None, root2_data).expect("add root2");

    let mut child1_data = HashMap::new();
    child1_data.insert(Property::B, vec!["aa".into()]);
    let child1 = t
        .add_node(Some(root1), child1_data)
        .expect("add child to root1");

    let mut child2_data = HashMap::new();
    child2_data.insert(Property::W, vec!["bb".into()]);
    let child2 = t
        .add_node(Some(root2), child2_data)
        .expect("add child to root2");

    let preorder: Vec<usize> = t.preorder_iter().collect();
    assert_eq!(preorder.len(), 4);
    assert!(preorder.contains(&root1));
    assert!(preorder.contains(&root2));
    assert!(preorder.contains(&child1));
    assert!(preorder.contains(&child2));

    assert_eq!(t.get_parent(child1), Some(root1));
    assert_eq!(t.get_parent(child2), Some(root2));
}

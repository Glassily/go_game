//! 记录层修改标记、原子保存与桌面文件操作回归测试。

use std::fs;

use go_game::{Color, GameInfo, GoRecord, Move, Point};

#[test]
fn loaded_and_saved_documents_report_clean_and_navigation_stays_clean() {
    let mut record = GoRecord::new(9);
    assert!(record.is_modified(), "新建未保存文档应提示有改动");

    record.load_sgf(go_game::parse("(;FF[4]SZ[9];B[aa];W[bb])").unwrap());
    assert!(!record.is_modified(), "成功载入后应视为已保存");
    let tree_before_navigation = go_game::export(&record.tree).unwrap();
    record.last();
    record.first();
    record.next();
    record.prev();
    assert!(!record.is_modified(), "浏览节点不应产生未保存改动");
    assert_eq!(
        go_game::export(&record.tree).unwrap(),
        tree_before_navigation
    );
}

#[test]
fn editing_undo_redo_and_saved_clean_state_are_tracked() {
    let mut record = GoRecord::new(9);
    record.mark_saved();
    assert!(!record.is_modified());

    record
        .add_move(Move::new(Color::Black, Point::new(2, 2)))
        .unwrap();
    assert!(record.is_modified(), "落子应标记未保存");
    record.undo();
    assert!(record.is_modified(), "撤销后应提示有改动");
    record.redo();
    assert!(record.is_modified());

    record.mark_saved();
    assert!(!record.is_modified());
    record.add_move(Move::pass(Color::White)).unwrap();
    assert!(record.is_modified());
}

#[test]
fn comment_mark_info_and_setup_edits_also_mark_document_modified() {
    let mut record = GoRecord::new(9);
    record.mark_saved();
    let root = record.get_current_root().unwrap();
    record.set_comment(root, "notes".to_string());
    assert!(record.is_modified());
    record.mark_saved();
    record.set_mark(Point::new(1, 1), go_game::record::StoneMark::Circle);
    assert!(record.is_modified());
    record.mark_saved();
    record.place_stone(Point::new(2, 2), Color::White);
    assert!(record.is_modified());
    record.mark_saved();
    let info = GameInfo {
        black: Some("Tester".to_string()),
        ..GameInfo::default()
    };
    record.set_game_info(&info).unwrap();
    assert!(record.is_modified());
}

#[test]
fn invalid_game_info_edit_does_not_mark_document_modified() {
    let mut record = GoRecord::new(9).handicap(3);
    record
        .add_move(Move::new(Color::White, Point::new(4, 4)))
        .unwrap();
    record.mark_saved();
    let mut info = record.get_game_info();
    info.handicap = Some("4".to_string());
    assert!(record.set_game_info(&info).is_err());
    assert!(!record.is_modified(), "被拒绝的信息编辑不应产生未保存修改");
}

#[test]
fn saving_replaces_existing_file_without_leaving_temporary_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("saved.sgf");
    fs::write(&path, "old content").unwrap();

    let mut record = GoRecord::new(9);
    record
        .add_move(Move::new(Color::Black, Point::new(3, 3)))
        .unwrap();
    record.save_to_file(&path).unwrap();
    record.mark_saved();

    let content = fs::read_to_string(&path).unwrap();
    assert!(content.contains("B[dd]"), "保存后应写入新的 SGF 内容");
    assert!(!content.contains("old content"));
    let leftovers: Vec<_> = fs::read_dir(directory.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name != "saved.sgf")
        .collect();
    assert!(leftovers.is_empty(), "保存成功后不应残留临时文件");
}

#[test]
fn save_failure_keeps_original_file_intact_and_returns_error() {
    let directory = tempfile::tempdir().unwrap();
    // 目标名是一个目录，Windows/Linux 都会拒绝原子替换。
    let directory_target = directory.path().join("not-a-file");
    fs::create_dir(&directory_target).unwrap();
    let record = GoRecord::new(9);
    assert!(record.save_to_file(&directory_target).is_err());
    assert!(directory_target.is_dir(), "失败后目标仍应保持原样");
    let leftovers: Vec<_> = fs::read_dir(directory.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name != "not-a-file")
        .collect();
    assert!(leftovers.is_empty(), "失败后应清理临时文件");
}

#[test]
fn create_new_file_refuses_to_overwrite_existing_content() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("new.sgf");
    let record = GoRecord::new(9);
    record.write_new_file(&path).unwrap();
    let original = fs::read(&path).unwrap();
    assert!(record.write_new_file(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
}

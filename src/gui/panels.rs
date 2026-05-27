use eframe::egui;
use egui::{Color32, Layout, Sense, Stroke, Vec2};
use std::collections::HashMap;

use super::board::draw_board;
use super::helpers::{dialog_separator, dialog_window, section_label, styled_button};
use go_game::model::Color;
use go_game::record::NodeInfo;

pub(super) fn top_panel(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    egui::Panel::top("top_panel").show_inside(ui, |ui| {
        // 菜单栏
        egui::MenuBar::new().ui(ui, |ui| {
            file_menu(gui, ui);
            edit_menu(gui, ui);
            view_menu(gui, ui);
            help_menu(gui, ui);
        });

        // 导航按钮行 移至 file_menu/等中复用
        ui.horizontal(|ui| {
            let tree_count = gui.record.get_roots().len();
            let current_root_idx = gui
                .record
                .get_current_root()
                .and_then(|r| gui.record.get_roots().iter().position(|&x| x == r))
                .map(|i| i + 1)
                .unwrap_or(1);
            let tree_label = if tree_count > 1 {
                format!("Tree {}/{}", current_root_idx, tree_count)
            } else {
                "Tree".to_string()
            };
            if ui.button(tree_label).clicked() {
                gui.show_tree_selector = true;
            }

            let in_special_mode = gui.marking_mode || gui.placing_mode;
            if ui.button("|<").clicked() && !in_special_mode {
                gui.record.first();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }
            if ui.button("<").clicked() && !in_special_mode {
                gui.record.prev();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }
            if ui.button(">").clicked() && !in_special_mode {
                gui.record.next();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }
            if ui.button(">|").clicked() && !in_special_mode {
                gui.record.last();
                gui.scroll_to_node = gui.record.current_index();
                gui.sync_comment_edit();
            }

            if ui.selectable_label(false, "Swap").clicked() {
                gui.move_order_offset = 1 - gui.move_order_offset;
            }

            ui.separator();

            if ui.selectable_label(gui.placing_mode, "Place").clicked() {
                gui.placing_mode = !gui.placing_mode;
                if gui.placing_mode {
                    gui.placing_color = gui.record.next_to_move();
                    if gui.move_order_offset == 1 {
                        gui.placing_color = gui.placing_color.opposite();
                    }
                }
            }

            if gui.placing_mode {
                ui.separator();
                let color_text = if gui.placing_color == Color::Black {
                    "Black"
                } else {
                    "White"
                };
                if ui
                    .selectable_label(
                        gui.placing_color == Color::Black,
                        format!("{} ■", color_text),
                    )
                    .clicked()
                {
                    gui.placing_color = gui.placing_color.opposite();
                }
            }

            ui.separator();

            if ui.selectable_label(gui.marking_mode, "Mark").clicked() {
                gui.marking_mode = !gui.marking_mode;
                if gui.marking_mode {
                    gui.show_mark_panel = true;
                }
            }

            if gui.marking_mode {
                ui.separator();
                ui.label("Mark:");
                let is_letter_mark =
                    matches!(gui.current_mark, go_game::record::StoneMark::Letter(_));
                if ui.selectable_label(is_letter_mark, "A").clicked() {
                    gui.current_mark = go_game::record::StoneMark::Letter(0);
                }

                for (mark, label) in [
                    (go_game::record::StoneMark::Circle, "○"),
                    (go_game::record::StoneMark::Triangle, "△"),
                    (go_game::record::StoneMark::Square, "□"),
                    (go_game::record::StoneMark::XMark, "X"),
                ]
                .iter()
                {
                    let is_selected = gui.current_mark == *mark;
                    if ui.selectable_label(is_selected, *label).clicked() {
                        gui.current_mark = *mark;
                    }
                }

                if ui.button("Clear").clicked() && gui.edit_mode {
                    gui.record.clear_marks();
                }
            }
        });
    });
}

pub(super) fn file_menu(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    ui.menu_button("File", |ui| {
        if ui.button("New").clicked() {
            gui.show_new_game_dialog = true;
            gui.current_file_path = None;
            ui.close();
        }
        if ui.button("Open SGF").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("sgf file", &["sgf"])
                .pick_file()
            {
                match gui.record.load_from_file(&path) {
                    Ok(()) => {
                        gui.sync_comment_edit();
                        gui.current_file_path = Some(path);
                        gui.marking_mode = false;
                        gui.placing_mode = false;
                        let info = gui.record.get_game_info();
                        gui.info_game_name = info.game_name.unwrap_or_default();
                        gui.info_black = info.black.unwrap_or_default();
                        gui.info_black_rank = info.black_rank.unwrap_or_default();
                        gui.info_white = info.white.unwrap_or_default();
                        gui.info_white_rank = info.white_rank.unwrap_or_default();
                        gui.info_event = info.event.unwrap_or_default();
                        gui.info_round = info.round.unwrap_or_default();
                        gui.info_place = info.place.unwrap_or_default();
                        gui.info_date = info.date.unwrap_or_default();
                        gui.info_komi = info.komi.clone().unwrap_or_default();
                        gui.info_result = info.result.unwrap_or_default();
                        gui.info_rules = info.rules.clone().unwrap_or_default();
                        gui.info_handicap = info.handicap.unwrap_or_default();
                        gui.info_black_team = info.black_team.unwrap_or_default();
                        gui.info_white_team = info.white_team.unwrap_or_default();
                        gui.info_user = info.user.unwrap_or_default();
                        if let Some(ref rules) = info.rules {
                            gui.new_game_rules = rules.clone();
                        }
                        if let Some(ref komi) = info.komi {
                            gui.new_game_komi = komi.clone();
                        }
                    }
                    Err(e) => {
                        gui.show_error_window = true;
                        gui.error_message = match e {
                            go_game::GoError::Io(err) => format!("Failed to read file: {}", err),
                            go_game::GoError::Parse(err) => format!("SGF parse error: {}", err),
                            _ => format!("Failed to load file: {}", e),
                        };
                    }
                }
            }
            ui.close();
        }
        if ui.button("Save").clicked() {
            if let Some(ref path) = gui.current_file_path {
                if let Err(e) = gui.record.save_to_file(path) {
                    gui.show_error_window = true;
                    gui.error_message = format!("Failed to save file: {}", e);
                }
            } else {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("sgf file", &["sgf"])
                    .save_file()
                {
                    if let Err(e) = gui.record.save_to_file(&path) {
                        gui.show_error_window = true;
                        gui.error_message = format!("Failed to save file: {}", e);
                    } else {
                        gui.current_file_path = Some(path);
                    }
                }
            }
            ui.close();
        }
        if ui.button("Save As").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("sgf file", &["sgf"])
                .save_file()
            {
                if let Err(e) = gui.record.save_to_file(&path) {
                    gui.show_error_window = true;
                    gui.error_message = format!("Failed to save file: {}", e);
                } else {
                    gui.current_file_path = Some(path);
                }
            }
            ui.close();
        }
        if ui.button("Quit").clicked() {
            std::process::exit(0);
        }
    });
}

pub(super) fn edit_menu(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    ui.menu_button("Edit", |ui| {
        if ui.button("Undo (Ctrl+Z)").clicked() && gui.edit_mode {
            gui.record.undo();
            ui.close();
        }
        if ui.button("Redo (Ctrl+Shift+Z)").clicked() && gui.edit_mode {
            gui.record.redo();
            ui.close();
        }
        if ui
            .button(format!(
                "Toggle Edit Mode ({})",
                if gui.edit_mode { "ON" } else { "OFF" }
            ))
            .clicked()
        {
            gui.edit_mode = !gui.edit_mode;
            ui.close();
        }
    });
}

pub(super) fn view_menu(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    ui.menu_button("View", |ui| {
        if ui.checkbox(&mut gui.dark_theme, "Dark theme").clicked() {
            if gui.dark_theme {
                ui.ctx().set_visuals(egui::Visuals::dark());
            } else {
                ui.ctx().set_visuals(egui::Visuals::light());
            }
        }
        ui.checkbox(&mut gui.show_tree, "Show game tree");
        ui.checkbox(&mut gui.show_coords, "Show coordinates");
        ui.checkbox(&mut gui.show_comment_panel, "Show comment panel");
        ui.checkbox(&mut gui.show_next_moves, "Show next moves");
        ui.checkbox(&mut gui.show_move_numbers, "Show move numbers");
    });
}

pub(super) fn help_menu(_gui: &mut super::GoGui, ui: &mut egui::Ui) {
    ui.menu_button("Help", |ui| {
        ui.label("Go SGF Editor");
    });
}

pub(super) fn central_panel(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    egui::CentralPanel::default().show_inside(ui, |ui| {
        let avail = ui.available_rect_before_wrap();

        if gui.show_tree {
            let win_w = avail.width();
            let base_panel_w = (win_w * 0.28).clamp(200.0, 420.0);
            let coef = (win_w / 1200.0).clamp(0.6, 1.2);
            let tree_w = (base_panel_w * coef).min(win_w * 0.6);

            let gap = 8.0;

            let board_area_w = (avail.width() - tree_w - gap).max(120.0);

            let left_rect =
                egui::Rect::from_min_size(avail.min, Vec2::new(board_area_w, avail.height()));
            let tree_rect = egui::Rect::from_min_max(
                egui::pos2(avail.right() - tree_w, avail.top()),
                egui::pos2(avail.right(), avail.bottom()),
            );

            ui.scope_builder(
                egui::UiBuilder::new()
                    .sense(Sense::click())
                    .max_rect(left_rect),
                |ui| {
                    let avail_child = ui.available_rect_before_wrap();
                    let board_size = avail_child.width().min(avail_child.height());
                    let center = avail_child.center();
                    let min_pos = center - Vec2::splat(board_size * 0.5);
                    let board_rect = egui::Rect::from_min_size(min_pos, Vec2::splat(board_size));

                    let response = ui.allocate_rect(board_rect, egui::Sense::click());
                    let board_rect = response.rect;

                    let next_moves = if gui.show_next_moves {
                        gui.record.get_variation_moves()
                    } else {
                        vec![]
                    };
                    let last_move = gui.record.get_current_move_info().map(|(c, p, _)| (p, c));
                    let moves_to_show = if gui.show_move_numbers {
                        gui.record.get_moves_to_current()
                    } else {
                        vec![]
                    };
                    draw_board(
                        ui,
                        board_rect,
                        &gui.record.board,
                        gui.show_coords,
                        &next_moves,
                        last_move,
                        gui.show_move_numbers,
                        &moves_to_show,
                        &gui.record.get_marks(),
                    );

                    // 点击处理与右键菜单逻辑等仍由 panels 实现
                    if response.clicked() && !gui.show_context_window && !gui.board_disabled {
                        if let Some(pos) = response.interact_pointer_pos() {
                            if let Some(pt) = super::board::screen_pos_to_point(
                                board_rect,
                                pos,
                                gui.record.board_size(),
                            ) {
                                if !gui.edit_mode {
                                    return;
                                }
                                if gui.marking_mode {
                                    let marks = gui.record.get_marks();
                                    if let Some(existing) = marks.get(&pt) {
                                        if *existing == gui.current_mark {
                                            gui.record.remove_mark(pt);
                                        } else {
                                            gui.record.set_mark(pt, gui.current_mark);
                                        }
                                    } else {
                                        gui.record.set_mark(pt, gui.current_mark);
                                    }
                                } else if gui.placing_mode {
                                    let stones = gui.record.get_stones();
                                    if let Some(existing_color) = stones.get(&pt) {
                                        if *existing_color == gui.placing_color {
                                            gui.record.remove_stone(pt);
                                        } else {
                                            gui.record.place_stone(pt, gui.placing_color);
                                        }
                                    } else {
                                        gui.record.place_stone(pt, gui.placing_color);
                                    }
                                } else {
                                    let mut next_color = gui.record.next_to_move();
                                    if gui.move_order_offset == 1 {
                                        next_color = next_color.opposite();
                                    }
                                    let mv = go_game::model::Move::new(next_color, pt);
                                    if let Err(e) = gui.record.add_move(mv) {
                                        gui.show_illegal_move_popup = true;
                                        gui.illegal_move_error = Some(format!("{:?}", e));
                                    }
                                }
                            }
                        }
                    }

                    if response.secondary_clicked()
                        && !gui.show_context_window
                        && !gui.board_disabled
                    {
                        if let Some(pos) = response.interact_pointer_pos() {
                            if let Some(pt) = super::board::screen_pos_to_point(
                                board_rect,
                                pos,
                                gui.record.board_size(),
                            ) {
                                gui.context_node = gui.record.find_move_at_point(pt);
                                gui.context_point = Some(pt);
                                gui.context_pos = pos;
                                gui.context_window_seq = gui.context_window_seq.wrapping_add(1);
                                gui.show_context_window = true;
                            }
                        }
                    }

                    gui.board_rect = board_rect;
                },
            );

            ui.scope_builder(
                egui::UiBuilder::new()
                    .layout(Layout::top_down(egui::Align::LEFT))
                    .sense(Sense::click())
                    .max_rect(tree_rect),
                |ui| {
                    if gui.show_comment_panel {
                        ui.label("Comment");
                        ui.add(egui::TextEdit::multiline(&mut gui.comment_edit).desired_rows(4));
                        ui.horizontal(|ui| {
                            if ui.button("Save").clicked() && gui.edit_mode {
                                if let Some(i) = gui.record.current_index() {
                                    gui.record.set_comment(i, gui.comment_edit.clone());
                                }
                            }
                            if ui.button("Clear").clicked() {
                                gui.comment_edit.clear();
                            }
                        });
                        ui.separator();
                    }

                    ui.label("Game Tree");

                    let node_views: Vec<(usize, NodeInfo)> = gui.record.all_nodes();
                    let max_depth = node_views.iter().map(|t| t.1.depth).max().unwrap_or(0);

                    let mut col_map: HashMap<usize, usize> = HashMap::new();
                    let mut next_col: usize = 1;
                    fn assign_cols(
                        tree: &go_game::sgf::GameTree,
                        idx: usize,
                        col_map: &mut HashMap<usize, usize>,
                        next_col: &mut usize,
                        parent_col: usize,
                    ) {
                        if col_map.contains_key(&idx) {
                            return;
                        }
                        col_map.insert(idx, parent_col);
                        let children = tree.get_children(idx).to_vec();
                        if children.is_empty() {
                            return;
                        }
                        let mut iter = children.into_iter();
                        if let Some(first) = iter.next() {
                            assign_cols(tree, first, col_map, next_col, parent_col);
                        }
                        for c in iter {
                            let this_col = *next_col;
                            *next_col += 1;
                            assign_cols(tree, c, col_map, next_col, this_col);
                        }
                    }
                    if let Some(root) = gui.record.get_current_root() {
                        assign_cols(&gui.record.tree, root, &mut col_map, &mut next_col, 0);
                    }

                    let max_col = col_map.values().copied().max().unwrap_or(0);
                    let row_h = 36.0;
                    let col_w = 40.0;
                    let dot_size = 16.0;
                    let canvas_w = (max_col as f32 + 1.0) * col_w + 20.0;
                    let canvas_h = (max_depth as f32 + 2.0) * row_h + 20.0;

                    let scroll_to_node = gui.scroll_to_node;
                    gui.scroll_to_node = None;

                    egui::ScrollArea::both().show_viewport(ui, |ui, _viewport| {
                        ui.set_min_width(canvas_w.min(tree_w - 8.0));
                        ui.allocate_space(Vec2::new(canvas_w, canvas_h));
                        let origin = ui.min_rect().min;
                        let painter = ui.painter();

                        let mut nodes_sorted = node_views.clone();
                        nodes_sorted.sort_by(|a, b| {
                            a.1.depth.cmp(&b.1.depth).then_with(|| {
                                let ca = col_map.get(&a.0).copied().unwrap_or(0);
                                let cb = col_map.get(&b.0).copied().unwrap_or(0);
                                ca.cmp(&cb)
                            })
                        });
                        let mut pos_map: HashMap<usize, egui::Pos2> = HashMap::new();
                        let mut rect_map: HashMap<usize, egui::Rect> = HashMap::new();
                        for (idx, info) in &nodes_sorted {
                            let col = col_map.get(idx).copied().unwrap_or(0) as f32;
                            let x = origin.x + 12.0 + col * col_w;
                            let y = origin.y + 8.0 + info.depth as f32 * row_h;
                            let node_rect = egui::Rect::from_min_size(
                                egui::pos2(x, y),
                                Vec2::new(dot_size + 8.0, dot_size + 8.0),
                            );
                            pos_map.insert(*idx, node_rect.center());
                            rect_map.insert(*idx, node_rect);
                        }

                        if let Some(target_idx) = scroll_to_node {
                            if let Some(target_rect) = rect_map.get(&target_idx) {
                                ui.scroll_to_rect(*target_rect, Some(egui::Align::Center));
                            }
                        }

                        for (idx, _info) in &nodes_sorted {
                            if let Some(parent) = gui.record.tree.get_parent(*idx) {
                                if let (Some(&a), Some(&b)) =
                                    (pos_map.get(&parent), pos_map.get(idx))
                                {
                                    let mid_y = (a.y + b.y) * 0.5;
                                    let p1 = egui::Pos2::new(a.x, mid_y);
                                    let p2 = egui::Pos2::new(b.x, mid_y);
                                    painter.line_segment(
                                        [a, p1],
                                        Stroke::new(1.0, Color32::from_gray(160)),
                                    );
                                    painter.line_segment(
                                        [p1, p2],
                                        Stroke::new(1.0, Color32::from_gray(160)),
                                    );
                                    painter.line_segment(
                                        [p2, b],
                                        Stroke::new(1.0, Color32::from_gray(160)),
                                    );
                                }
                            }
                        }

                        for (idx, info) in &nodes_sorted {
                            let node_rect = rect_map.get(idx).copied().unwrap();
                            let resp = ui.interact(
                                node_rect,
                                egui::Id::new(format!("node_{}", idx)),
                                egui::Sense::click(),
                            );
                            let center = node_rect.center();
                            if gui.record.current_index() == Some(*idx) {
                                painter.rect_filled(
                                    node_rect.expand(4.0),
                                    4.0,
                                    Color32::from_rgb(200, 230, 255),
                                );
                            }
                            match info.kind {
                                1 => {
                                    painter.circle_filled(center, dot_size * 0.45, Color32::BLACK);
                                }
                                2 => {
                                    painter.circle_filled(center, dot_size * 0.45, Color32::WHITE);
                                    painter.circle_stroke(
                                        center,
                                        dot_size * 0.45,
                                        Stroke::new(1.0, Color32::BLACK),
                                    );
                                }
                                _ => {
                                    painter.circle_filled(
                                        center,
                                        dot_size * 0.25,
                                        Color32::from_gray(120),
                                    );
                                }
                            }
                            if resp.clicked() {
                                gui.record.go_to_index(*idx);
                                gui.comment_edit = info.comment.clone().unwrap_or_default();
                            }
                            if resp.secondary_clicked() {
                                gui.tree_context_node = Some(*idx);
                                gui.tree_context_pos = node_rect.center();
                                gui.tree_window_seq = gui.tree_window_seq.wrapping_add(1);
                                gui.show_tree_context_menu = true;
                            }
                            if let Some(c) = &info.comment {
                                painter.text(
                                    egui::pos2(node_rect.right() + 6.0, node_rect.center().y - 6.0),
                                    egui::Align2::LEFT_TOP,
                                    c.clone(),
                                    egui::FontId::proportional(12.0),
                                    Color32::BLACK,
                                );
                            }
                        }
                    });
                },
            );
        } else {
            let board_size = avail.width().min(avail.height());
            let center = avail.center();
            let min_pos = center - Vec2::splat(board_size * 0.5);
            let board_rect = egui::Rect::from_min_size(min_pos, Vec2::splat(board_size));

            let response = ui.allocate_rect(board_rect, egui::Sense::click());
            let board_rect = response.rect;

            let next_moves = if gui.show_next_moves {
                gui.record.get_variation_moves()
            } else {
                vec![]
            };
            let last_move = gui.record.get_current_move_info().map(|(c, p, _)| (p, c));
            let moves_to_show = if gui.show_move_numbers {
                gui.record.get_moves_to_current()
            } else {
                vec![]
            };
            draw_board(
                ui,
                board_rect,
                &gui.record.board,
                gui.show_coords,
                &next_moves,
                last_move,
                gui.show_move_numbers,
                &moves_to_show,
                &gui.record.get_marks(),
            );

            if response.clicked() && !gui.show_context_window && !gui.board_disabled {
                if let Some(pos) = response.interact_pointer_pos() {
                    if let Some(pt) =
                        super::board::screen_pos_to_point(board_rect, pos, gui.record.board_size())
                    {
                        if !gui.edit_mode {
                            return;
                        }
                        if gui.placing_mode {
                            let stones = gui.record.get_stones();
                            if let Some(existing_color) = stones.get(&pt) {
                                if *existing_color == gui.placing_color {
                                    gui.record.remove_stone(pt);
                                } else {
                                    gui.record.place_stone(pt, gui.placing_color);
                                }
                            } else {
                                gui.record.place_stone(pt, gui.placing_color);
                            }
                        } else if gui.marking_mode {
                            let marks = gui.record.get_marks();
                            if let Some(existing) = marks.get(&pt) {
                                if *existing == gui.current_mark {
                                    gui.record.remove_mark(pt);
                                } else {
                                    gui.record.set_mark(pt, gui.current_mark);
                                }
                            } else {
                                gui.record.set_mark(pt, gui.current_mark);
                            }
                        } else {
                            let mut next_color = gui.record.next_to_move();
                            if gui.move_order_offset == 1 {
                                next_color = next_color.opposite();
                            }
                            let mv = go_game::model::Move::new(next_color, pt);
                            if let Err(e) = gui.record.add_move(mv) {
                                gui.show_illegal_move_popup = true;
                                gui.illegal_move_error = Some(format!("{:?}", e));
                            }
                        }
                    }
                }
            }

            if response.secondary_clicked() && !gui.show_context_window {
                if let Some(pos) = response.interact_pointer_pos() {
                    if let Some(pt) =
                        super::board::screen_pos_to_point(board_rect, pos, gui.record.board_size())
                    {
                        gui.context_node = gui.record.find_move_at_point(pt);
                        gui.context_point = Some(pt);
                        gui.context_pos = pos;
                        gui.context_window_seq = gui.context_window_seq.wrapping_add(1);
                        gui.show_context_window = true;
                    }
                }
            }

            gui.board_rect = board_rect;
        }
    });
}

pub(super) fn status_bar(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    egui::Panel::bottom("status").show_inside(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!(
                "Move: {}/{}",
                gui.record.current_move_number(),
                gui.record.total_moves()
            ));
            ui.separator();
            let mut next_color = gui.record.next_to_move();
            if gui.move_order_offset == 1 {
                next_color = next_color.opposite();
            }
            ui.label(format!(
                "Next: {}",
                if next_color == Color::Black {
                    "Black"
                } else {
                    "White"
                }
            ));
            ui.separator();
            ui.label(format!(
                "Captures - Black: {}  White: {}",
                gui.record.black_captures, gui.record.white_captures
            ));
            ui.separator();
            ui.label(format!("Nodes: {}", gui.record.tree.count_lived_nodes()));
            ui.separator();
            ui.label(format!(
                "Edit: {}",
                if gui.edit_mode { "ON" } else { "OFF" }
            ));
            ui.separator();
            if gui.marking_mode {
                let marks_count = gui.record.get_marks().len();
                ui.label(
                    egui::RichText::new(format!("Mark: {:?} ({})", gui.current_mark, marks_count))
                        .color(Color32::from_rgb(200, 100, 100)),
                );
                ui.separator();
            }
            if ui.button("Comment").clicked() {
                gui.show_comment_panel = true;
            }
            ui.separator();
            if ui.button("Game Info").clicked() {
                let info = gui.record.get_game_info();
                gui.info_game_name = info.game_name.unwrap_or_default();
                gui.info_black = info.black.unwrap_or_default();
                gui.info_black_rank = info.black_rank.unwrap_or_default();
                gui.info_white = info.white.unwrap_or_default();
                gui.info_white_rank = info.white_rank.unwrap_or_default();
                gui.info_event = info.event.unwrap_or_default();
                gui.info_round = info.round.unwrap_or_default();
                gui.info_place = info.place.unwrap_or_default();
                gui.info_date = info.date.unwrap_or_default();
                gui.info_komi = info.komi.unwrap_or_default();
                gui.info_result = info.result.unwrap_or_default();
                gui.info_rules = info.rules.unwrap_or_default();
                gui.info_handicap = info.handicap.unwrap_or_default();
                gui.info_black_team = info.black_team.unwrap_or_default();
                gui.info_white_team = info.white_team.unwrap_or_default();
                gui.info_user = info.user.unwrap_or_default();
                gui.show_info_window = true;
            }
        });
    });
}

pub(super) fn info_window(gui: &mut super::GoGui, ctx: &egui::Context) {
    if !gui.show_info_window {
        return;
    }
    gui.board_disabled = true;
    dialog_window("Game Info")
        .resizable(true)
        .default_width(520.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_width(480.0);
                ui.add_space(super::SPACING);
                ui.heading(egui::RichText::new("Game Information").strong());
                dialog_separator(ui);
                section_label(ui, "Basic Info");
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label("Title:");
                    ui.add(
                        egui::TextEdit::singleline(&mut gui.info_game_name).desired_width(440.0),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Event:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_event).desired_width(180.0),
                        );
                        ui.label("Round:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_round).desired_width(100.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Place:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_place).desired_width(200.0),
                        );
                        ui.label("Date:");
                        ui.add(egui::TextEdit::singleline(&mut gui.info_date).desired_width(140.0));
                    });
                });
                dialog_separator(ui);
                section_label(ui, "Players");
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Black:");
                            ui.text_edit_singleline(&mut gui.info_black);
                            ui.label("Rank:");
                            ui.text_edit_singleline(&mut gui.info_black_rank);
                            ui.label("Team:");
                            ui.text_edit_singleline(&mut gui.info_black_team);
                        });
                        ui.add_space(20.0);
                        ui.vertical(|ui| {
                            ui.label("White:");
                            ui.text_edit_singleline(&mut gui.info_white);
                            ui.label("Rank:");
                            ui.text_edit_singleline(&mut gui.info_white_rank);
                            ui.label("Team:");
                            ui.text_edit_singleline(&mut gui.info_white_team);
                        });
                    });
                });
                dialog_separator(ui);
                section_label(ui, "Game Settings");
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Rules:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_rules).desired_width(120.0),
                        );
                        ui.label("Komi:");
                        ui.add(egui::TextEdit::singleline(&mut gui.info_komi).desired_width(80.0));
                        ui.label("Handicap:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_handicap).desired_width(60.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Result:");
                        ui.add(
                            egui::TextEdit::singleline(&mut gui.info_result).desired_width(200.0),
                        );
                    });
                });
                dialog_separator(ui);
                section_label(ui, "User");
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("User:");
                        ui.add(egui::TextEdit::singleline(&mut gui.info_user).desired_width(380.0));
                    });
                });
                ui.add_space(super::SECTION_SPACING);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if styled_button(ui, "Close", false).clicked() {
                            gui.show_info_window = false;
                        }
                        if styled_button(ui, "Save", true).clicked() {
                            let info = go_game::record::GameInfo {
                                game_name: if gui.info_game_name.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_game_name.clone())
                                },
                                black: if gui.info_black.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_black.clone())
                                },
                                black_rank: if gui.info_black_rank.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_black_rank.clone())
                                },
                                white: if gui.info_white.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_white.clone())
                                },
                                white_rank: if gui.info_white_rank.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_white_rank.clone())
                                },
                                event: if gui.info_event.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_event.clone())
                                },
                                round: if gui.info_round.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_round.clone())
                                },
                                place: if gui.info_place.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_place.clone())
                                },
                                date: if gui.info_date.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_date.clone())
                                },
                                komi: if gui.info_komi.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_komi.clone())
                                },
                                result: if gui.info_result.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_result.clone())
                                },
                                rules: if gui.info_rules.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_rules.clone())
                                },
                                handicap: if gui.info_handicap.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_handicap.clone())
                                },
                                black_team: if gui.info_black_team.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_black_team.clone())
                                },
                                white_team: if gui.info_white_team.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_white_team.clone())
                                },
                                user: if gui.info_user.is_empty() {
                                    None
                                } else {
                                    Some(gui.info_user.clone())
                                },
                            };
                            gui.record.set_game_info(&info);
                            gui.show_info_window = false;
                        }
                    });
                });
                ui.add_space(super::SPACING);
            });
        });
}

pub(super) fn error_window(gui: &mut super::GoGui, ctx: &egui::Context) {
    if !gui.show_error_window {
        return;
    }
    dialog_window("Error").resizable(false).show(ctx, |ui| {
        ui.add_space(super::SPACING);
        ui.label(
            egui::RichText::new(&gui.error_message)
                .color(Color32::from_rgb(180, 50, 50))
                .size(14.0),
        );
        ui.add_space(super::SECTION_SPACING);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if styled_button(ui, "OK", true).clicked() {
                    gui.show_error_window = false;
                    gui.error_message = String::new();
                }
            });
        });
        ui.add_space(super::SPACING);
    });
}

pub(super) fn illegal_move_popup(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    if !gui.show_illegal_move_popup {
        return;
    }
    gui.board_disabled = true;
    dialog_window("Illegal Move")
        .resizable(false)
        .default_width(360.0)
        .show(ui.ctx(), |ui| {
            ui.add_space(super::SPACING);
            ui.label(
                egui::RichText::new(gui.illegal_move_error.as_deref().unwrap_or("Unknown error"))
                    .color(Color32::from_rgb(200, 100, 50))
                    .size(14.0),
            );
            ui.add_space(super::SECTION_SPACING);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if styled_button(ui, "OK", true).clicked() {
                        gui.show_illegal_move_popup = false;
                        gui.illegal_move_error = None;
                    }
                });
            });
            ui.add_space(super::SPACING);
        });
}

pub(super) fn context_menu(gui: &mut super::GoGui, ctx: &egui::Context) {
    if !gui.show_context_window {
        return;
    }
    let node_idx = gui.context_node;
    let mut close_context = false;
    let inner = dialog_window("Move Options")
        .id(egui::Id::new(format!(
            "move_options_{}",
            gui.context_window_seq
        )))
        .default_width(240.0)
        .default_pos(gui.context_pos)
        .show(ctx, |ui| {
            ui.add_space(super::SPACING);
            if let Some(pt) = gui.context_point {
                let board_size = gui.record.board_size();
                ui.label(
                    egui::RichText::new(format!("Position: {}", pt.to_gtp(board_size))).size(14.0),
                );
                ui.add_space(super::SPACING);
            }
            if let Some(idx) = node_idx {
                ui.label(format!("Node: {}", idx));
                ui.add_space(super::SPACING);
            }
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(idx) = node_idx {
                        if styled_button(ui, "Go to", true).clicked() {
                            gui.record.go_to_index(idx);
                            gui.context_node = None;
                            gui.context_point = None;
                            close_context = true;
                            ui.close();
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new("Cancel")
                                .min_size(Vec2::new(80.0, super::BUTTON_HEIGHT)),
                        )
                        .clicked()
                    {
                        gui.context_node = None;
                        close_context = true;
                        ui.close();
                    }
                });
            });
            ui.add_space(super::SPACING);
        });
    if close_context {
        gui.show_context_window = false;
    }
    // 保存窗口位置以便下次打开使用（只有在窗口实际显示时更新）
    if let Some(ir) = inner {
        gui.context_pos = ir.response.rect.min;
    }
}

pub(super) fn tree_context_menu(gui: &mut super::GoGui, ctx: &egui::Context) {
    if !gui.show_tree_context_menu {
        return;
    }
    let node_idx = gui.tree_context_node;
    let mut close_tree_context = false;
    let inner = dialog_window("Tree Options")
        .id(egui::Id::new(format!(
            "tree_options_{}",
            gui.tree_window_seq
        )))
        .default_width(240.0)
        .default_pos(gui.tree_context_pos)
        .show(ctx, |ui| {
            ui.add_space(super::SPACING);
            if let Some(idx) = node_idx {
                ui.label(format!("Node: {}", idx));
                ui.add_space(super::SPACING);
            }
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(idx) = node_idx {
                        if styled_button(ui, "Go to", true).clicked() {
                            gui.record.go_to_index(idx);
                            gui.comment_edit = gui
                                .record
                                .all_nodes()
                                .into_iter()
                                .find(|(i, _)| *i == idx)
                                .map(|(_, info)| info.comment.unwrap_or_default())
                                .unwrap_or_default();
                            gui.tree_context_node = None;
                            close_tree_context = true;
                            ui.close();
                        }
                    }
                    if let Some(idx) = node_idx {
                        if !gui.record.is_root(idx) && gui.edit_mode {
                            if styled_button(ui, "Delete Subtree", true).clicked() {
                                gui.confirm_delete_node = Some(idx);
                                gui.show_delete_confirm = true;
                                gui.tree_context_node = None;
                                close_tree_context = true;
                                ui.close();
                            }
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new("Cancel")
                                .min_size(Vec2::new(80.0, super::BUTTON_HEIGHT)),
                        )
                        .clicked()
                    {
                        gui.tree_context_node = None;
                        close_tree_context = true;
                        ui.close();
                    }
                });
            });
            ui.add_space(super::SPACING);
        });
    if close_tree_context {
        gui.show_tree_context_menu = false;
    }
    // 保存窗口位置（只有在窗口实际显示时更新）
    if let Some(ir) = inner {
        gui.tree_context_pos = ir.response.rect.min;
    }
}

pub(super) fn delete_confirm_dialog(gui: &mut super::GoGui, ctx: &egui::Context) {
    if !gui.show_delete_confirm {
        return;
    }
    gui.board_disabled = true;
    let mut close_dialog = false;
    dialog_window("Confirm Delete")
        .resizable(false)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(super::SPACING);
            ui.label(
                egui::RichText::new("Are you sure you want to delete this subtree?").size(14.0),
            );
            ui.label(
                egui::RichText::new("This action cannot be undone.")
                    .size(12.0)
                    .color(Color32::from_gray(140)),
            );
            ui.add_space(super::SECTION_SPACING);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if styled_button(ui, "Cancel", false).clicked() {
                        close_dialog = true;
                    }
                    if styled_button(ui, "Delete", true).clicked() {
                        if let Some(idx) = gui.confirm_delete_node {
                            if let Err(e) = gui.record.delete_subtree(idx) {
                                gui.error_message = format!("Delete failed: {}", e);
                                gui.show_error_window = true;
                            }
                        }
                        close_dialog = true;
                    }
                });
            });
            ui.add_space(super::SPACING);
        });
    if close_dialog {
        gui.show_delete_confirm = false;
        gui.confirm_delete_node = None;
    }
}

pub(super) fn new_game_dialog(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    if !gui.show_new_game_dialog {
        return;
    }
    gui.board_disabled = true;
    let mut close_dialog = false;
    dialog_window("New Game")
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.set_width(340.0);
            ui.add_space(super::SPACING);
            section_label(ui, "Board Size");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for size in &[19u8, 13, 9] {
                    if ui
                        .radio(
                            gui.new_game_board_size == *size,
                            format!("{}x{}", size, size),
                        )
                        .clicked()
                    {
                        gui.new_game_board_size = *size;
                    }
                }
            });
            dialog_separator(ui);
            section_label(ui, "Rules");
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let rules_list = ["Japanese", "Chinese", "AGA", "New Zealand"];
                for rule in &rules_list {
                    if ui.radio(gui.new_game_rules == *rule, *rule).clicked() {
                        gui.new_game_rules = rule.to_string();
                        if !gui.new_game_komi_edited {
                            gui.new_game_komi = super::default_komi(rule).to_string();
                        }
                    }
                }
            });
            dialog_separator(ui);
            section_label(ui, "Komi");
            ui.add_space(6.0);
            ui.text_edit_singleline(&mut gui.new_game_komi);
            dialog_separator(ui);
            section_label(ui, "Handicap");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let handicaps = [0u8, 2, 3, 4, 5];
                for &h in &handicaps {
                    let label = if h == 0 {
                        "None"
                    } else {
                        &format!("{} stones", h)
                    };
                    if ui.radio(gui.new_game_handicap == h, label).clicked() {
                        gui.new_game_handicap = h;
                        if h > 0 && !gui.new_game_komi_edited {
                            gui.new_game_komi = "0.5".to_string();
                        }
                    }
                }
            });
            ui.add_space(super::SECTION_SPACING);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if styled_button(ui, "Cancel", false).clicked() {
                        close_dialog = true;
                    }
                    if styled_button(ui, "Create", true).clicked() {
                        if gui.new_game_from_tree_selector {
                            gui.record.add_root(
                                gui.new_game_board_size,
                                &gui.new_game_rules,
                                &gui.new_game_komi,
                                gui.new_game_handicap,
                            );
                            gui.scroll_to_node = gui.record.current_index();
                            gui.sync_comment_edit();
                        } else {
                            let mut record =
                                go_game::record::GoRecord::new(gui.new_game_board_size);
                            if gui.new_game_handicap > 0 {
                                record = record.handicap(gui.new_game_handicap);
                            }
                            gui.record = record;
                            gui.marking_mode = false;
                            gui.placing_mode = false;
                            gui.record
                                .set_root_property(go_game::Property::GM, vec!["1".to_string()]);
                            gui.record
                                .set_root_property(go_game::Property::FF, vec!["4".to_string()]);
                            gui.record.set_root_property(
                                go_game::Property::SZ,
                                vec![gui.new_game_board_size.to_string()],
                            );
                            gui.record.set_root_property(
                                go_game::Property::RU,
                                vec![gui.new_game_rules.clone()],
                            );
                            gui.record.set_root_property(
                                go_game::Property::KM,
                                vec![gui.new_game_komi.clone()],
                            );
                            if gui.new_game_handicap > 0 {
                                gui.record.set_root_property(
                                    go_game::Property::HA,
                                    vec![gui.new_game_handicap.to_string()],
                                );
                            }
                            gui.record.first();
                            gui.info_game_name.clear();
                            gui.info_black.clear();
                            gui.info_black_rank.clear();
                            gui.info_white.clear();
                            gui.info_white_rank.clear();
                            gui.info_event.clear();
                            gui.info_round.clear();
                            gui.info_place.clear();
                            gui.info_date.clear();
                            gui.info_result.clear();
                            gui.info_komi = gui.new_game_komi.clone();
                            gui.info_rules = gui.new_game_rules.clone();
                            gui.info_handicap = if gui.new_game_handicap > 0 {
                                gui.new_game_handicap.to_string()
                            } else {
                                String::new()
                            };
                            gui.info_black_team.clear();
                            gui.info_white_team.clear();
                            gui.info_user.clear();
                            gui.comment_edit.clear();
                        }
                        close_dialog = true;
                    }
                });
            });
            ui.add_space(super::SPACING);
        });
    if close_dialog {
        gui.show_new_game_dialog = false;
        gui.new_game_from_tree_selector = false;
    }
}

pub(super) fn tree_selector_dialog(gui: &mut super::GoGui, ui: &mut egui::Ui) {
    if !gui.show_tree_selector {
        return;
    }
    gui.board_disabled = true;
    let roots: Vec<usize> = gui.record.get_roots().to_vec();
    let current_root = gui.record.get_current_root();
    dialog_window("Select Tree")
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.set_width(280.0);
            ui.add_space(super::SPACING);
            section_label(ui, "Choose a tree to load:");
            ui.add_space(8.0);
            for (i, &root_idx) in roots.iter().enumerate() {
                let is_current = Some(root_idx) == current_root;
                let label = format!("Tree {}", i + 1);
                if ui.selectable_label(is_current, &label).clicked() {
                    gui.record.switch_to_root(root_idx);
                    gui.scroll_to_node = gui.record.current_index();
                    gui.sync_comment_edit();
                    gui.show_tree_selector = false;
                }
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Add Tree").clicked() {
                    gui.show_tree_selector = false;
                    gui.new_game_from_tree_selector = true;
                    gui.show_new_game_dialog = true;
                }
                if ui.button("Cancel").clicked() {
                    gui.show_tree_selector = false;
                }
            });
        });
}

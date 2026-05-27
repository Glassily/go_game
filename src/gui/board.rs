use eframe::egui;
use egui::{Color32, Stroke};
use std::collections::HashMap;

use go_game::Board;
use go_game::model::{Color, Point};
use go_game::record::StoneMark;

pub(crate) fn draw_board(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    board: &Board,
    show_coords: bool,
    next_moves: &[(Color, Option<Point>)],
    last_move: Option<(Option<Point>, Color)>,
    show_move_numbers: bool,
    moves_to_show: &[(Color, Option<Point>, usize)],
    board_marks: &HashMap<Point, StoneMark>,
) {
    let painter = ui.painter_at(rect);
    let size = board.size as usize;

    // 绘制棋盘背景（木纹色）
    painter.rect_filled(rect, 0.0, Color32::from_rgb(230, 190, 120));

    // 计算棋盘内边距和绘制区域
    let pad = (rect.width() * 0.05).clamp(5.0, 40.0);
    let inner_rect = rect.shrink(2.0);
    let drawing_rect = egui::Rect::from_min_max(
        inner_rect.min + egui::vec2(pad, pad),
        inner_rect.max - egui::vec2(pad, pad),
    );
    let cell = drawing_rect.width() / ((size as f32 - 1.0).max(1.0));

    // 绘制网格线
    for i in 0..size {
        let x = drawing_rect.left() + i as f32 * cell;
        let y = drawing_rect.top() + i as f32 * cell;
        painter.line_segment(
            [
                egui::pos2(x, drawing_rect.top()),
                egui::pos2(x, drawing_rect.bottom()),
            ],
            Stroke::new(1.2, Color32::BLACK),
        );
        painter.line_segment(
            [
                egui::pos2(drawing_rect.left(), y),
                egui::pos2(drawing_rect.right(), y),
            ],
            Stroke::new(1.2, Color32::BLACK),
        );
    }

    // 绘制星位（天元和四个角的星）
    let star_points = match size {
        19 => vec![3, 9, 15], // 4-4、4-10、10-4、10-10、天元
        13 => vec![3, 9],     // 4-4、4-10、10-4、10-10
        9 => vec![2, 6],      // 3-3、3-7、7-3、7-7
        _ => vec![],
    };
    for &sx in &star_points {
        for &sy in &star_points {
            if sx < size && sy < size {
                let cx = drawing_rect.left() + sx as f32 * cell;
                let cy = drawing_rect.top() + sy as f32 * cell;
                let star_radius = cell * 0.08;
                painter.circle_filled(egui::pos2(cx, cy), star_radius, Color32::BLACK);
            }
        }
    }

    // 坐标标签
    if show_coords {
        let font_id = egui::FontId::proportional((cell * 0.35).max(1.0));
        let offset = cell * 0.15;
        // 横坐标（A-T，跳过 I）
        for x in 0..size {
            let cx = drawing_rect.left() + x as f32 * cell;
            let label = if x >= 8 {
                ((b'A' + x as u8 + 1) as char).to_string()
            } else {
                ((b'A' + x as u8) as char).to_string()
            };
            painter.text(
                egui::pos2(cx, drawing_rect.bottom() + offset * 2.0),
                egui::Align2::CENTER_CENTER,
                label,
                font_id.clone(),
                Color32::BLACK,
            );
        }
        // 纵坐标（从上到下递增）
        for y in 0..size {
            let cy = drawing_rect.top() + y as f32 * cell;
            let label = (size - y).to_string();
            painter.text(
                egui::pos2(drawing_rect.right() + offset, cy),
                egui::Align2::LEFT_CENTER,
                label,
                font_id.clone(),
                Color32::BLACK,
            );
        }
    }

    // 绘制所有棋子
    for y in 0..size {
        for x in 0..size {
            let pt = Point {
                x: x as u8,
                y: y as u8,
            };
            if let Some(col) = board.get(pt) {
                let cx = drawing_rect.left() + x as f32 * cell;
                let cy = drawing_rect.top() + y as f32 * cell;
                let radius = cell * 0.42;
                match col {
                    Color::Black => {
                        painter.circle_filled(egui::pos2(cx, cy), radius, Color32::from_gray(10));
                    }
                    Color::White => {
                        painter.circle_filled(egui::pos2(cx, cy), radius, Color32::from_gray(240));
                        painter.circle_stroke(
                            egui::pos2(cx, cy),
                            radius,
                            Stroke::new(1.0, Color32::BLACK),
                        );
                    }
                }
            }
        }
    }

    // 绘制下一步提示（半透明棋子，跳过 pass）
    for &(col, pt_opt) in next_moves {
        if let Some(pt) = pt_opt {
            let cx = drawing_rect.left() + pt.x as f32 * cell;
            let cy = drawing_rect.top() + pt.y as f32 * cell;
            let radius = cell * 0.42;
            match col {
                Color::Black => {
                    let base = Color32::from_gray(10);
                    painter.circle_filled(egui::pos2(cx, cy), radius, base.gamma_multiply(0.4));
                }
                Color::White => {
                    let base = Color32::from_gray(240);
                    painter.circle_filled(egui::pos2(cx, cy), radius, base.gamma_multiply(0.4));
                    painter.circle_stroke(
                        egui::pos2(cx, cy),
                        radius,
                        Stroke::new(1.0, Color32::GRAY),
                    );
                }
            }
        }
    }

    // 独立绘制最后落子高亮（红色圆圈），不受 show_move_numbers 影响
    if let Some((Some(lp), _)) = last_move {
        let cx = drawing_rect.left() + lp.x as f32 * cell;
        let cy = drawing_rect.top() + lp.y as f32 * cell;
        let radius = cell * 0.42;
        painter.circle_stroke(
            egui::pos2(cx, cy),
            radius * 1.15,
            Stroke::new(2.0, Color32::from_rgb(220, 50, 50)),
        );
    }

    // 绘制手数（仅对有效位置，即棋盘上仍有棋子的位置）
    if show_move_numbers {
        for &(col, pt_opt, move_num) in moves_to_show {
            if let Some(pt) = pt_opt {
                if board.get(pt) == Some(col) {
                    let cx = drawing_rect.left() + pt.x as f32 * cell;
                    let cy = drawing_rect.top() + pt.y as f32 * cell;
                    let font_size = (cell * 0.4).max(8.0);
                    let font_id = egui::FontId::proportional(font_size);
                    let text = move_num.to_string();
                    let text_color = if col == Color::Black {
                        Color32::WHITE
                    } else {
                        Color32::BLACK
                    };
                    painter.text(
                        egui::pos2(cx, cy),
                        egui::Align2::CENTER_CENTER,
                        text,
                        font_id,
                        text_color,
                    );
                }
            }
        }
    }

    // 绘制棋盘标记
    for (pt, mark) in board_marks {
        let cx = drawing_rect.left() + pt.x as f32 * cell;
        let cy = drawing_rect.top() + pt.y as f32 * cell;
        let mark_size = cell * 0.35;

        match mark {
            StoneMark::Circle => {
                painter.circle_stroke(
                    egui::pos2(cx, cy),
                    mark_size,
                    Stroke::new(2.5, Color32::from_rgb(220, 50, 50)),
                );
            }
            StoneMark::Triangle => {
                let p1 = egui::pos2(cx, cy - mark_size);
                let p2 = egui::pos2(cx - mark_size * 0.866, cy + mark_size * 0.5);
                let p3 = egui::pos2(cx + mark_size * 0.866, cy + mark_size * 0.5);
                painter.add(egui::Shape::convex_polygon(
                    vec![p1, p2, p3],
                    Color32::from_rgb(50, 120, 220),
                    Stroke::new(2.5, Color32::from_rgb(50, 120, 220)),
                ));
            }
            StoneMark::Square => {
                let half = mark_size * 0.8;
                let p1 = egui::pos2(cx - half, cy - half);
                let p2 = egui::pos2(cx + half, cy - half);
                let p3 = egui::pos2(cx + half, cy + half);
                let p4 = egui::pos2(cx - half, cy + half);
                painter.add(egui::Shape::convex_polygon(
                    vec![p1, p2, p3, p4],
                    Color32::from_rgb(50, 180, 50).linear_multiply(0.0),
                    Stroke::new(2.5, Color32::from_rgb(50, 180, 50)),
                ));
            }
            StoneMark::XMark => {
                let offset = mark_size * 0.7;
                painter.line_segment(
                    [
                        egui::pos2(cx - offset, cy - offset),
                        egui::pos2(cx + offset, cy + offset),
                    ],
                    Stroke::new(3.0, Color32::from_rgb(200, 50, 50)),
                );
                painter.line_segment(
                    [
                        egui::pos2(cx + offset, cy - offset),
                        egui::pos2(cx - offset, cy + offset),
                    ],
                    Stroke::new(3.0, Color32::from_rgb(200, 50, 50)),
                );
            }
            StoneMark::Letter(idx) => {
                let letter = if *idx < 26 {
                    (b'A' + *idx as u8) as char
                } else {
                    (b'a' + (*idx - 26) as u8) as char
                };
                let font_size = (cell * 0.5).max(10.0);
                let font_id = egui::FontId::proportional(font_size);
                painter.text(
                    egui::pos2(cx, cy),
                    egui::Align2::CENTER_CENTER,
                    letter.to_string(),
                    font_id,
                    Color32::from_rgb(50, 100, 200),
                );
            }
        }
    }
}

/// 将屏幕坐标转换为棋盘坐标
///
/// # 返回值
/// - `Some(Point)`: 棋盘上的有效落点
/// - `None`: 超出棋盘区域
pub(crate) fn screen_pos_to_point(rect: egui::Rect, pos: egui::Pos2, size: u8) -> Option<Point> {
    let pad = (rect.width() * 0.05).clamp(5.0, 40.0);
    let inner_rect = rect.shrink(2.0);
    let drawing_rect = egui::Rect::from_min_max(
        inner_rect.min + egui::vec2(pad, pad),
        inner_rect.max - egui::vec2(pad, pad),
    );
    if !drawing_rect.contains(pos) {
        return None;
    }
    let cell = drawing_rect.width() / ((size as f32 - 1.0).max(1.0));
    let fx = (pos.x - drawing_rect.left()) / cell;
    let fy = (pos.y - drawing_rect.top()) / cell;
    let xi = fx.round() as i32;
    let yi = fy.round() as i32;
    if xi >= 0 && yi >= 0 && (xi as u8) < size && (yi as u8) < size {
        Some(Point {
            x: xi as u8,
            y: yi as u8,
        })
    } else {
        None
    }
}

//! The Idle previews, the weather-dependent rows and the About header and update row.

use super::tests::{facts, facts_in, texts, view};
use super::*;
use crate::draw::{Node, TextStyle};
use crate::lang::Lang;

fn weather_facts(on: bool) -> SheetFacts {
    let mut f = facts();
    f.settings.weather = on;
    f
}

fn preview_targets(targets: &[SheetTarget]) -> Vec<Rect> {
    (0..6u8)
        .map(|i| {
            targets
                .iter()
                .find(|t| t.id == FocusId::Row(0, i))
                .expect("a preview cell")
                .rect
        })
        .collect()
}

#[test]
fn previews_in_two_rows_of_three() {
    let (list, targets) = sheet_build(&facts(), &view(Section::Idle));
    let cells = preview_targets(&targets);
    let width = (layout::R - layout::X - 20.0) / 3.0;
    assert!(
        cells[3].y >= cells[0].y + cells[0].h + 4.0 - 1e-9,
        "rows keep a gap"
    );
    for (i, c) in cells.iter().enumerate() {
        assert!((c.w - width).abs() < 1e-9, "cell {i} is {} wide", c.w);
        let (col, row) = (i % 3, i / 3);
        assert!(
            (c.x - cells[col].x).abs() < 1e-9 && (c.y - cells[row * 3].y).abs() < 1e-9,
            "cell {i} is off the grid"
        );
    }
    assert!(cells[0].x < cells[1].x && cells[1].x < cells[2].x);
    assert!(cells[3].y > cells[0].y + cells[0].h - 1e-9);
    assert!((cells[0].x - layout::X).abs() < 1e-9);
    assert!(cells[2].x + cells[2].w <= layout::R + 1e-9);
    let insets: Vec<f64> = list
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Inset { scale, .. } => Some(*scale),
            _ => None,
        })
        .collect();
    assert_eq!(insets, vec![0.76; 6]);
}

#[test]
fn the_selected_preview_sits_on_a_soft_tile_and_no_cell_is_framed() {
    let (list, targets) = sheet_build(&facts(), &view(Section::Idle));
    let cells = preview_targets(&targets);
    let cell = cells[0];
    let fill = list.nodes.iter().any(|n| {
        matches!(n, Node::Fill { rect, radius, ink: Ink::FloorHigh }
            if (rect.x - cell.x).abs() < 1e-9 && (rect.w - cell.w).abs() < 1e-9
                && (*radius - 6.0).abs() < 1e-9)
    });
    assert!(fill, "the selected cell has a rounded FloorHigh tile");
    for c in &cells {
        let framed = list.nodes.iter().any(|n| {
            matches!(n, Node::Stroke { points, .. }
                if (points[0].0 - c.x - 0.5).abs() < 1e-9 && (points[0].1 - c.y - 0.5).abs() < 1e-9)
        });
        assert!(!framed, "cell at {}, {} has a frame", c.x, c.y);
    }
    let stations = list
        .nodes
        .iter()
        .filter(|n| {
            matches!(n, Node::Station { x, y, .. }
            if *x >= cell.x && *x <= cell.x + cell.w && *y >= cell.y && *y <= cell.y + cell.h)
        })
        .count();
    assert_eq!(stations, 0, "no inner square");
}

#[test]
fn weather_off_hides_location_and_unit() {
    for lang in Lang::ALL {
        let mut f = facts_in(lang);
        f.settings.weather = false;
        let (_, targets) = sheet_build(&f, &view(Section::Idle));
        assert!(
            !targets
                .iter()
                .any(|t| matches!(t.id, FocusId::Row(5 | 6, _))),
            "{lang:?}"
        );
        assert!(targets.iter().any(|t| t.id == FocusId::Row(4, 0)));
    }
    let (list, _) = sheet_build(&weather_facts(false), &view(Section::Idle));
    let all = texts(&list);
    assert!(!all.contains(&"Konum".to_owned()) && !all.contains(&"Birim".to_owned()));
}

#[test]
fn weather_on_shows_them() {
    let (list, targets) = sheet_build(&weather_facts(true), &view(Section::Idle));
    let all = texts(&list);
    assert!(all.contains(&"Konum".to_owned()) && all.contains(&"Birim".to_owned()));
    for row in [5u8, 6] {
        assert!(
            targets
                .iter()
                .any(|t| matches!(t.id, FocusId::Row(r, _) if r == row)),
            "row {row}"
        );
    }
}

#[test]
fn about_icon_is_56() {
    assert!((ICON_DIP - 56.0).abs() < 1e-9);
}

#[test]
fn update_is_one_row() {
    let (list, targets) = sheet_build(&facts(), &view(Section::About));
    let button = target_for_action(&targets, &SheetAction::UpdateCheck);
    let label = list
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Text { rect, text, .. } if &**text == "G\u{dc}NCEL" => Some(*rect),
            _ => None,
        })
        .expect("the update state");
    let top = layout::FIRST_ROW + ICON_DIP + 24.0 + 56.0;
    assert!(button.y >= top && button.y + button.h <= top + layout::ROW);
    assert!(label.y >= top && label.y + label.h <= top + layout::ROW);
    assert!(
        label.x + label.w <= button.x,
        "the state is left of the button"
    );
    let heads = list
        .nodes
        .iter()
        .filter(|n| matches!(n, Node::Text { rect, style: TextStyle::Name, .. } if rect.x >= layout::X && rect.y >= top && rect.y < top + layout::ROW))
        .count();
    assert_eq!(heads, 1, "one label in the row");
}

fn target_for_action(targets: &[SheetTarget], a: &SheetAction) -> Rect {
    targets
        .iter()
        .find(|t| &t.action == a)
        .expect("target")
        .rect
}

/// The lowest edge of any rectangle of the Idle page in the worst case: English, weather on
/// and the city field shown.
fn idle_bottom(lang: Lang) -> f64 {
    let mut f = facts_in(lang);
    f.settings.location = crate::settings::LocationMode::City;
    f.settings.weather = true;
    let (list, targets) = sheet_build(&f, &view(Section::Idle));
    let nodes = list.nodes.iter().filter_map(|n| match n {
        Node::Fill { rect, .. } | Node::Text { rect, .. } => Some(*rect),
        _ => None,
    });
    nodes
        .chain(targets.iter().map(|t| t.rect))
        .filter(|r| r.x >= layout::X - 1.0 && r.h < 200.0)
        .map(|r| r.y + r.h)
        .fold(0.0, f64::max)
}

#[test]
fn the_idle_page_ends_at_or_above_554_in_the_worst_case() {
    let bottom = idle_bottom(Lang::En);
    assert!(bottom <= 554.0 + 1e-9, "ends at {bottom}");
}

#[test]
fn the_grid_has_room_under_the_section_line_and_above_the_rows() {
    let (list, targets) = sheet_build(&facts(), &view(Section::Idle));
    let all = texts(&list);
    assert!(!all.contains(&"KAPALI ADA".to_owned()), "no caption line");
    let cells = preview_targets(&targets);
    let section_line_bottom = 58.0 + 16.0;
    assert!(
        (cells[0].y - (section_line_bottom + 12.0)).abs() < 1e-9,
        "grid at {}",
        cells[0].y
    );
    let grid_bottom = cells[3].y + cells[3].h;
    assert!(
        grid_bottom <= 190.0 - 6.0,
        "the rows still start at 190: {grid_bottom}"
    );
    for (i, c) in cells.iter().enumerate() {
        let caption = list
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Text {
                    rect,
                    style: TextStyle::Label,
                    ..
                } if rect.x > c.x && rect.x < c.x + c.w && rect.y > c.y && rect.y < c.y + c.h => {
                    Some(*rect)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("cell {i} has a caption"));
        assert!(
            caption.y + caption.h <= c.y + c.h - 3.0 + 1e-9,
            "cell {i} caption inside its pad"
        );
    }
}

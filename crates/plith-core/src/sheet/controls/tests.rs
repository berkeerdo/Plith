#![allow(clippy::float_cmp)] // geometry constants are exact
use super::*;

fn osd(on: bool) -> SettingChange {
    SettingChange::Osd(on)
}

fn fills(p: &Page) -> Vec<(Rect, f64, Ink)> {
    p.nodes
        .iter()
        .filter_map(|n| match n {
            Node::Fill { rect, radius, ink } => Some((*rect, *radius, *ink)),
            _ => None,
        })
        .collect()
}

fn text_of(p: &Page, s: &str) -> (Rect, Ink) {
    p.nodes
        .iter()
        .find_map(|n| match n {
            Node::Text {
                rect, text, ink, ..
            } if &**text == s => Some((*rect, *ink)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("text {s} drawn"))
}

fn inside(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

#[test]
fn choice_selected_cell_is_filled() {
    let mut p = Page::new(Lang::En);
    p.choice(
        0,
        0.0,
        vec![word("AAA", true, osd(true)), word("BBB", false, osd(false))],
        true,
    );
    let all = fills(&p);
    let (box_rect, _, _) = *all
        .iter()
        .find(|(_, r, ink)| *r == 6.0 && *ink == Ink::Track)
        .expect("segment box border");
    let (cell, radius, _) = *all
        .iter()
        .find(|(_, _, ink)| *ink == Ink::Ink)
        .expect("selected cell fill");
    assert_eq!(radius, 4.0);
    assert!(inside(box_rect, cell));
    let (picked, picked_ink) = text_of(&p, "AAA");
    assert_eq!(picked_ink, Ink::Floor);
    assert!(inside(cell, picked));
    let (other, other_ink) = text_of(&p, "BBB");
    assert_eq!(other_ink, Ink::Muted);
    assert!(!inside(cell, other));
    // 1 DIP border plus 2 DIP padding on the left, 9 DIP side padding in a cell.
    assert!((cell.x - (box_rect.x + 3.0)).abs() < 1e-9);
    assert!((cell.w - (3.0 * ADVANCE + 18.0)).abs() < 1e-9);
}

#[test]
fn toggle_is_a_switch() {
    let knob_x = |on: bool| {
        let mut p = Page::new(Lang::En);
        p.toggle(0, 0.0, on, osd(!on), true);
        assert!(!p.nodes.iter().any(|n| matches!(n, Node::Text { .. })));
        assert!(!p.nodes.iter().any(|n| matches!(n, Node::Station { .. })));
        let all = fills(&p);
        let (sw, radius, _) = all[0];
        assert_eq!((sw.w, sw.h, radius), (36.0, 20.0, 10.0));
        let knob = all
            .iter()
            .find(|(r, _, _)| r.w == 12.0 && r.h == 12.0)
            .expect("knob");
        assert!(inside(sw, knob.0));
        if on {
            assert_eq!(all[0].2, Ink::Ink);
            assert_eq!(knob.2, Ink::Floor);
        } else {
            assert_eq!(all[0].2, Ink::Track);
            assert_eq!(knob.2, Ink::Muted);
        }
        knob.0.x
    };
    assert!((knob_x(true) - knob_x(false) - 16.0).abs() < 1e-9);
}

#[test]
fn button_is_boxed() {
    let mut p = Page::new(Lang::En);
    let w = p.button(0, 0, 0.0, "OPEN", SheetAction::OpenFolder);
    let all = fills(&p);
    let (outer, radius, ink) = all[0];
    assert_eq!((radius, ink), (6.0, Ink::Track));
    assert!((outer.x + outer.w - R).abs() < 1e-9);
    assert!((outer.w - w).abs() < 1e-9);
    let (inner, inner_radius, inner_ink) = all[1];
    assert_eq!((inner_radius, inner_ink), (5.0, Ink::Floor));
    assert!(inside(outer, inner));
    let (text, text_ink) = text_of(&p, "OPEN");
    assert_eq!(text_ink, Ink::Ink);
    assert!(inside(inner, text));
    assert!(w >= 60.0);
}

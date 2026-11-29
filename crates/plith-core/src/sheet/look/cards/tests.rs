use super::{CARD_THUMB_H, CARD_THUMB_W, blurb_lines};
use crate::draw::{ArtId, Ink, Node, Rect, TextStyle};
use crate::lang::Lang;
use crate::settings::change::SettingChange;
use crate::sheet::tests::{facts, view};
use crate::sheet::{
    FocusId, Section, SheetAction, SheetFacts, SheetTarget, sheet_build, sheet_hit,
};
use crate::theme::registry::{Registry, ThemeId};

const SLOT_W: f64 = 99.2;
const SLOT_STEP: f64 = SLOT_W + 8.0;
const EPS: f64 = 1e-9;

fn pick(id: &ThemeId) -> SheetAction {
    SheetAction::Change(SettingChange::Theme(id.clone()))
}

fn card_targets(targets: &[SheetTarget]) -> Vec<&SheetTarget> {
    targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Change(SettingChange::Theme(_))))
        .collect()
}

/// Facts whose cards are the built-in registry's, as the app builds them.
fn registry_facts(lang: Lang) -> SheetFacts {
    let mut f = facts();
    f.lang = lang;
    f.themes = Registry::builtin()
        .packs()
        .iter()
        .zip(0x800..)
        .map(|(pack, art)| crate::sheet::ThemeCard {
            id: ThemeId::parse(&pack.id).unwrap(),
            name: crate::lang::upper(&pack.name, Lang::Tr),
            blurb: pack.blurb(lang.code()).to_owned(),
            art: ArtId(art),
        })
        .collect();
    f
}

#[test]
fn five_slots_for_registry_cards() {
    for f in [facts(), registry_facts(Lang::Tr)] {
        let (_, targets) = sheet_build(&f, &view(Section::Look));
        let cards = card_targets(&targets);
        assert_eq!(cards.len(), f.themes.len());
        for (k, (target, card)) in cards.iter().zip(&f.themes).enumerate() {
            #[allow(clippy::cast_precision_loss)] // a few slots
            let x = 204.0 + k as f64 * SLOT_STEP;
            assert!(
                (target.rect.x - x).abs() < EPS,
                "slot {k}: {}",
                target.rect.x
            );
            assert!((target.rect.w - SLOT_W).abs() < EPS, "slot {k} width");
            assert_eq!(target.id, FocusId::Row(0, u8::try_from(k).unwrap()));
            assert_eq!(target.action, pick(&card.id));
        }
    }
    let facts = registry_facts(Lang::En);
    let ids: Vec<&str> = facts.themes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["gece", "halka", "firn", "kablo", "serit"]);
}

/// The first fill of `ink` with `radius` in the list.
fn fill_of(list: &[Node], ink: Ink, radius: f64) -> Vec<Rect> {
    list.iter()
        .filter_map(|n| match n {
            Node::Fill {
                rect,
                radius: r,
                ink: i,
            } if *i == ink && (*r - radius).abs() < EPS => Some(*rect),
            _ => None,
        })
        .collect()
}

#[test]
fn selected_card_has_ink_border() {
    let mut f = facts();
    for card in f.themes.clone() {
        f.settings.theme = card.id.clone();
        let (list, targets) = sheet_build(&f, &view(Section::Look));
        let at = targets.iter().find(|t| t.action == pick(&card.id)).unwrap();
        assert_eq!(
            fill_of(&list.nodes, Ink::Ink, 8.0),
            [at.rect],
            "{:?}",
            card.id
        );
        let inner = Rect {
            x: at.rect.x + 1.0,
            y: at.rect.y + 1.0,
            w: at.rect.w - 2.0,
            h: at.rect.h - 2.0,
        };
        assert_eq!(fill_of(&list.nodes, Ink::FloorHigh, 7.0), [inner]);
        // The others keep the quiet `Border` frame over the window's floor.
        let quiet = fill_of(&list.nodes, Ink::Border, 8.0);
        assert_eq!(quiet.len(), f.themes.len() - 1);
        assert!(!quiet.contains(&at.rect));
    }
}

#[test]
fn card_click_switches_theme() {
    let f = facts();
    let (_, targets) = sheet_build(&f, &view(Section::Look));
    for card in &f.themes {
        let t = targets.iter().find(|t| t.action == pick(&card.id)).unwrap();
        let (x, y) = (t.rect.x + 3.0, t.rect.y + t.rect.h - 3.0);
        assert_eq!(sheet_hit(&targets, x, y).unwrap().action, pick(&card.id));
    }
}

#[test]
fn a_card_stacks_image_name_and_blurb() {
    let f = registry_facts(Lang::De);
    let (list, targets) = sheet_build(&f, &view(Section::Look));
    for card in &f.themes {
        let at = targets.iter().find(|t| t.action == pick(&card.id)).unwrap();
        let image = list
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Image { rect, art } if *art == card.art => Some(*rect),
                _ => None,
            })
            .expect("the card's thumbnail");
        assert!((image.x - (at.rect.x + 6.0)).abs() < EPS);
        assert!((image.y - (at.rect.y + 6.0)).abs() < EPS);
        assert!((image.w - CARD_THUMB_W).abs() < EPS && (image.h - CARD_THUMB_H).abs() < EPS);
        let name = list
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Text {
                    rect,
                    text,
                    style: TextStyle::CardName,
                    ..
                } if **text == *card.name => Some(*rect),
                _ => None,
            })
            .expect("the card's name");
        assert!(name.y >= image.y + image.h);
        let blurb = list
            .nodes
            .iter()
            .filter_map(|n| match n {
                Node::Text {
                    rect,
                    style: TextStyle::CardBlurb,
                    ..
                } if (rect.x - name.x).abs() < EPS && rect.y > name.y => Some(*rect),
                _ => None,
            })
            .count();
        assert!(blurb >= 1);
    }
}

#[test]
fn every_blurb_wraps_to_at_most_three_lines_inside_the_card() {
    let registry = Registry::builtin();
    let ids: Vec<&str> = registry.packs().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["gece", "halka", "firn", "kablo", "serit"]);
    for lang in Lang::ALL {
        for pack in Registry::builtin().packs() {
            let lines = blurb_lines(pack.blurb(lang.code()));
            assert!(
                (1..=3).contains(&lines.len()),
                "{lang:?} {}: {lines:?}",
                pack.id
            );
        }
    }
}

#[test]
fn every_thumbnail_has_a_one_dip_border_outline_that_follows_its_shape() {
    let f = registry_facts(Lang::Tr);
    let (list, _) = sheet_build(&f, &view(Section::Look));
    for card in &f.themes {
        let image = list
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Image { rect, art } if *art == card.art => Some(*rect),
                _ => None,
            })
            .expect("the card's thumbnail");
        let outlines: Vec<&Vec<(f64, f64)>> = list
            .nodes
            .iter()
            .filter_map(|n| match n {
                Node::Stroke {
                    points,
                    width,
                    ink: Ink::Border,
                    dashed: false,
                } if (*width - 1.0).abs() < EPS
                    && points.iter().all(|&(x, y)| {
                        x >= image.x - EPS
                            && x <= image.x + image.w + EPS
                            && y >= image.y - EPS
                            && y <= image.y + image.h + EPS
                    })
                    && points.iter().any(|&(x, _)| x < image.x + 1.0) =>
                {
                    Some(points)
                }
                _ => None,
            })
            .collect();
        assert_eq!(outlines.len(), 1, "{:?}", card.id);
        let pts = outlines[0];
        // Closed, with the square top corners and the rounded bottom corners.
        assert_eq!(pts.first(), pts.last());
        let near = |p: (f64, f64), x: f64, y: f64| (p.0 - x).abs() < 0.6 && (p.1 - y).abs() < 0.6;
        assert!(pts.iter().any(|&p| near(p, image.x, image.y)), "top left");
        assert!(
            pts.iter().any(|&p| near(p, image.x + image.w, image.y)),
            "top right"
        );
        assert!(
            !pts.iter().any(|&p| near(p, image.x, image.y + image.h)),
            "bottom left is round"
        );
        assert!(
            !pts.iter()
                .any(|&p| near(p, image.x + image.w, image.y + image.h)),
            "bottom right is round"
        );
        assert!(pts.len() > 8, "the corners are arcs");
    }
}

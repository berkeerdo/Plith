#![allow(clippy::float_cmp)]

use super::*;
use crate::lang::Lang;
use crate::pages::audio::{PickMode, audio_page_reserved, audio_view};
use crate::pages::fixtures::{self, CLOCK};
use crate::pages::media::media_page;
use crate::pages::quick::{QuickFacts, quick_page};
use crate::pages::shelf::shelf_page;
use crate::pages::system::system_page;
use crate::settings::IdleLook;
use std::sync::Arc;

const RESERVE: f64 = 40.0;
const LANG: Lang = Lang::Tr;

fn quick() -> PageBuild {
    let facts = QuickFacts {
        look: IdleLook::Seal,
        previews: IdleLook::ALL.map(|_| {
            Arc::new(crate::draw::DisplayList {
                nodes: Vec::new(),
                size: (200.0, 40.0),
            })
        }),
        lang: LANG,
    };
    quick_page(&facts)
}

/// Every open page, built without a reserve, with its name for the failure message.
fn pages() -> Vec<(&'static str, PageBuild)> {
    let mut pages = vec![
        ("media", media_page(&fixtures::media_playing(), CLOCK, LANG)),
        (
            "media empty",
            media_page(&fixtures::media_empty(), CLOCK, LANG),
        ),
        ("system", system_page(&fixtures::system(), CLOCK, LANG)),
        ("shelf", shelf_page(CLOCK, LANG)),
        ("quick", quick()),
    ];
    pages.push(("welcome", welcome_placeholder()));
    pages
}

fn welcome_placeholder() -> PageBuild {
    let (nodes, targets) = crate::pages::tabbar::tabbar(None, "", LANG);
    PageBuild {
        list: crate::draw::DisplayList {
            nodes,
            size: (crate::pages::PAGE_W, crate::shapes::WELCOME.height),
        },
        targets,
        shape: crate::shapes::WELCOME,
    }
}

#[test]
fn every_page_clears_reserve() {
    for (name, page) in pages() {
        let cleared = clear(page, RESERVE);
        assert!(
            content_bottom(&cleared) <= cleared.list.size.1 - RESERVE,
            "{name}"
        );
        assert_eq!(cleared.shape.height, cleared.list.size.1, "{name}");
    }
    for facts in [
        fixtures::banana(),
        fixtures::potato(),
        fixtures::no_voicemeeter(),
        fixtures::no_voicemeeter_many(),
        fixtures::no_voicemeeter_no_endpoints(),
    ] {
        let view = audio_view(&facts, PickMode::None, LANG);
        let page = audio_page_reserved(&view, CLOCK, LANG, RESERVE);
        assert!(content_bottom(&page) <= page.list.size.1 - RESERVE, "audio");
    }
}

#[test]
fn zero_reserve_leaves_every_page_alone() {
    for (name, page) in pages() {
        assert_eq!(clear(page.clone(), 0.0), page, "{name}");
    }
}

#[test]
fn a_page_that_already_clears_keeps_its_height() {
    let page = system_page(&fixtures::system(), CLOCK, LANG);
    let bottom = content_bottom(&page);
    let cleared = clear(page.clone(), 4.0);
    if bottom + 4.0 <= page.list.size.1 {
        assert_eq!(cleared, page);
    } else {
        assert_eq!(cleared.list.size.1, bottom + 4.0);
    }
}

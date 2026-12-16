use super::*;
use crate::services::Services;
use crate::services::fixture::FixtureServices;
use plith_core::draw::Node;
use plith_core::lang::Lang;
use plith_core::launch::Fixture;

fn fixture_facts(kind: Fixture) -> Facts {
    FixtureServices::new(kind).facts()
}

fn inputs(facts: &Facts) -> Inputs<'_> {
    Inputs {
        facts,
        pick: PickMode::None,
        route_pick: RoutePick::Closed,
        clock: "21:47",
        welcome: None,
        probe: None,
        shelf: ShelfView::default(),
        idle: None,
        lang: Lang::Tr,
        reserve_bottom: 0.0,
    }
}

/// A paused fixture (its timeline then does not move between two reads).
fn paused_fixture() -> FixtureServices {
    let mut fixture = FixtureServices::new(Fixture::Banana);
    fixture.play_pause();
    let _ = fixture.drain();
    fixture
}

#[test]
fn dirty_follows_the_facts_that_changed() {
    let mut fixture = paused_fixture();
    let start = fixture.facts();
    assert_eq!(Dirty::between(&start, &fixture.facts()), Dirty::default());
    // A route of a strip that is not the microphone: the audio page only.
    fixture.toggle_route(2, 3);
    let routed = fixture.facts();
    assert_eq!(
        Dirty::between(&start, &routed),
        Dirty {
            pages: [true, false, false, false, false, false],
            pill: false,
        }
    );
    // The microphone: the audio and the system page.
    fixture.toggle_mic();
    let muted = fixture.facts();
    assert_eq!(
        Dirty::between(&routed, &muted),
        Dirty {
            pages: [true, false, false, true, false, false],
            pill: false,
        }
    );
    // The default output: the audio page, the media route and the pill.
    fixture.set_default_endpoint("r1280");
    let moved = fixture.facts();
    assert_eq!(
        Dirty::between(&muted, &moved),
        Dirty {
            pages: [true, true, false, false, false, true],
            pill: true,
        }
    );
    // Brightness: the system page only.
    fixture.set_brightness(20);
    assert_eq!(
        Dirty::between(&moved, &fixture.facts()),
        Dirty {
            pages: [false, false, false, true, false, false],
            pill: false,
        }
    );
    assert_eq!(
        Dirty::page(PageId::Media),
        Dirty {
            pages: [false, true, false, false, false, false],
            pill: false,
        }
    );
    assert!(!Dirty::default().any());
}

#[test]
fn an_equal_rebuild_keeps_every_arc() {
    let facts = paused_fixture().facts();
    let mut pages = Pages::new(&inputs(&facts));
    let before = pages.content();
    let all = Dirty {
        pages: [true; PAGE_COUNT],
        pill: true,
    };
    pages.rebuild(all, &inputs(&facts));
    let after = pages.content();
    for i in 0..PAGE_COUNT {
        assert!(Arc::ptr_eq(&before.pages[i], &after.pages[i]), "page {i}");
    }
    assert!(Arc::ptr_eq(&before.pill, &after.pill));
}

#[test]
fn content_holds_every_page_the_pill_and_the_art() {
    let facts = fixture_facts(Fixture::Banana);
    let pages = Pages::new(&inputs(&facts));
    let content = pages.content();
    for (i, list) in content.pages.iter().enumerate() {
        assert!(!list.nodes.is_empty(), "page {i} is empty");
        assert!((pages.shapes()[i].height - list.size.1).abs() < 1e-9);
    }
    assert!(!content.pill.nodes.is_empty());
    assert_eq!(content.art.len(), 1);
    let has_image = content.pages[1]
        .nodes
        .iter()
        .any(|n| matches!(n, Node::Image { .. }));
    assert!(has_image);
    assert!(!pages.targets()[PageId::Audio.index()].is_empty());
}

#[test]
fn no_art_publishes_no_art() {
    let mut facts = fixture_facts(Fixture::Bare);
    facts.art = None;
    facts.media.art = None;
    assert!(Pages::new(&inputs(&facts)).content().art.is_empty());
}

#[test]
fn rebuild_touches_only_the_dirty_lists() {
    let mut facts = fixture_facts(Fixture::Banana);
    let mut pages = Pages::new(&inputs(&facts));
    let before = pages.content();
    facts.system.brightness = Some(("DELL AW2725DF".to_string(), 20));
    facts.pill.value = Some(1);
    pages.rebuild(Dirty::page(PageId::System), &inputs(&facts));
    let after = pages.content();
    for i in 0..3 {
        assert!(Arc::ptr_eq(&before.pages[i], &after.pages[i]), "page {i}");
    }
    assert!(Arc::ptr_eq(&before.pill, &after.pill));
    assert_ne!(before.pages[3], after.pages[3]);
}

#[test]
fn a_taller_audio_page_changes_its_shape() {
    let banana = fixture_facts(Fixture::Banana);
    let potato = fixture_facts(Fixture::Potato);
    let short = Pages::new(&inputs(&banana)).shapes()[0];
    let tall = Pages::new(&inputs(&potato)).shapes()[0];
    assert!(tall.height > short.height);
}

#[test]
fn union_joins_two_dirty_sets() {
    let a = Dirty::page(PageId::Audio);
    let b = Dirty {
        pill: true,
        ..Dirty::page(PageId::Welcome)
    };
    assert_eq!(
        a.union(b),
        Dirty {
            pages: [true, false, false, false, true, true],
            pill: true,
        }
    );
    assert_eq!(Dirty::default().union(Dirty::default()), Dirty::default());
}

fn idle_facts() -> IdleFacts {
    IdleFacts {
        time: "14:05".into(),
        turn: None,
        now_sky: None,
        playing: None,
        seal: plith_core::pages::pill::PillFacts {
            output: "G733".into(),
            value: Some(62),
            state: plith_core::pages::pill::PillState::Live,
        },
        sound: None,
        lang: Lang::Tr,
        scroll_start: None,
        hint: None,
        brief: None,
        film: None,
    }
}

#[test]
fn a_dirty_pill_dirties_the_quick_page() {
    let pill = Dirty {
        pill: true,
        ..Dirty::default()
    };
    assert!(pill.with_quick().pages[PageId::Quick.index()]);
    assert!(!Dirty::default().with_quick().pages[PageId::Quick.index()]);
    let merged = Dirty::default().union(pill);
    assert!(merged.pages[PageId::Quick.index()]);
}

#[test]
fn the_quick_page_shows_the_look_and_six_previews() {
    let facts = fixture_facts(Fixture::Banana);
    let idle = idle_facts();
    let mut with = inputs(&facts);
    with.idle = Some((IdleLook::Seal, &idle));
    let build = build_page(PageId::Quick, &with);
    let looks = build
        .targets
        .iter()
        .filter(|t| matches!(t.action, plith_core::pages::Action::Look(_)))
        .count();
    assert_eq!(looks, 6);
    let insets = build
        .list
        .nodes
        .iter()
        .filter(|n| matches!(n, Node::Inset { .. }))
        .count();
    assert_eq!(insets, 6);
    // Before the idle model is attached the slot is the bare tab bar at the quick size.
    let bare = build_page(PageId::Quick, &inputs(&facts));
    assert_eq!(bare.shape, plith_core::shapes::QUICK);
    assert!(
        bare.targets
            .iter()
            .all(|t| !matches!(t.action, plith_core::pages::Action::Look(_)))
    );
}

#[test]
fn a_reserve_lifts_every_built_page_clear_of_the_strip() {
    let facts = fixture_facts(Fixture::Banana);
    let idle = idle_facts();
    let mut with = inputs(&facts);
    with.idle = Some((IdleLook::Seal, &idle));
    let plain = Pages::new(&with);
    with.reserve_bottom = 40.0;
    let reserved = Pages::new(&with);
    for page in PageId::ALL {
        let i = page.index();
        let height = reserved.shapes()[i].height;
        assert!((height - reserved.content().pages[i].size.1).abs() < 1e-9);
        assert!(height >= plain.shapes()[i].height, "{page:?}");
        for target in &reserved.targets()[i] {
            assert!(target.rect.y + target.rect.h <= height - 40.0, "{page:?}");
        }
    }
}

use super::*;
use crate::model::{level_of, warm_frames};
use plith_core::brief::Brief;
use plith_core::lang::Lang;
use plith_core::layout::RectPx;
use plith_core::pages::idle_pill::brief_pill;
use plith_core::shapes::BRIEF;
use plith_ipc::{LOOK_ROLES, Meter};

fn layout(width: i32, scale: f64) -> SurfaceLayout {
    SurfaceLayout {
        surface: RectPx {
            x: 0,
            y: 0,
            width,
            height: 80,
        },
        scale,
    }
}

fn brief_frame(percent: u8) -> SealFrame {
    let level = level_of(Meter::Volume, percent, false, "Speakers", "MUTED");
    SealFrame {
        shape: BRIEF,
        list: Arc::new(brief_pill(&Brief::Level(level), Lang::En)),
    }
}

#[test]
fn origin_centres_the_shape_in_the_surface() {
    let frame = brief_frame(40);
    let mut content = Content::default();
    let painted = paint_frame(&frame, &layout(640, 2.0), content.for_list(&frame.list));
    assert_eq!(painted.origin, (10.0, 0.0));
    assert_eq!(painted.shape, BRIEF);
}

#[test]
fn the_pill_list_is_the_frame_list() {
    let frame = brief_frame(40);
    let mut content = Content::default();
    let painted = paint_frame(&frame, &layout(640, 2.0), content.for_list(&frame.list));
    assert!(Arc::ptr_eq(&painted.content.pill, &frame.list));
}

#[test]
fn same_list_keeps_content_and_generation() {
    let frame = brief_frame(40);
    let mut content = Content::default();
    let (first, first_gen) = content.for_list(&frame.list);
    let (second, second_gen) = content.for_list(&frame.list);
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(first_gen, second_gen);
}

#[test]
fn new_list_bumps_the_generation() {
    let mut content = Content::default();
    let (_, first) = content.for_list(&brief_frame(40).list);
    let next = brief_frame(41);
    let (built, second) = content.for_list(&next.list);
    assert_eq!(second, first + 1);
    assert!(Arc::ptr_eq(&built.pill, &next.list));
    // Equal lists in two `Arc`s are two lists to the painter's cache.
    let (_, third) = content.for_list(&brief_frame(41).list);
    assert_eq!(third, second + 1);
}

#[test]
fn pages_are_empty_and_content_opacity_is_zero() {
    let [frame, _] = warm_frames("Speakers", "MUTED");
    let mut content = Content::default();
    let painted = paint_frame(&frame, &layout(640, 2.0), content.for_list(&frame.list));
    assert_eq!(painted.pages, PageLayers::empty());
    assert!(painted.content_opacity.abs() < f32::EPSILON);
    assert_eq!(painted.material, MaterialLayers::OPEN);
    assert_eq!(painted.live, LiveValues::default());
    assert!(painted.content.art.is_empty());
    assert!(
        painted
            .content
            .pages
            .iter()
            .all(|page| page.nodes.is_empty())
    );
}

#[test]
fn pill_of_maps_roles_and_punch() {
    let palette = Palette::setup();
    let look = Look {
        roles: palette.to_rgba8(),
        punch: true,
    };
    let pill = pill_of(&look);
    assert_eq!(pill.palette, Palette::from_rgba8(look.roles));
    assert_eq!(pill.palette.to_rgba8(), look.roles);
    assert!(pill.punch);
    assert_eq!(look.roles.len(), LOOK_ROLES);
    let plain = pill_of(&Look {
        punch: false,
        ..look
    });
    assert!(!plain.punch);
}

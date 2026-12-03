use super::*;

const ID: &str = "{0.0.0.00000000}.{1b2c3d4e-0000-0000-0000-000000000001}";
const RENDER: &str = r"\\?\SWD#MMDEVAPI#{0.0.0.00000000}.{1b2c3d4e-0000-0000-0000-000000000001}#{e6327cad-dcec-4949-ae8a-991e976a79d2}";

#[test]
fn wrap_adds_the_render_prefix_and_suffix() {
    assert_eq!(wrap_render_id(ID), RENDER);
}

#[test]
fn unwrap_reverses_wrap() {
    assert_eq!(unwrap_render_id(&wrap_render_id(ID)), Some(ID));
}

#[test]
fn unwrap_is_case_insensitive_on_the_fixed_parts() {
    let lower = RENDER.to_lowercase();
    assert_eq!(
        unwrap_render_id(&lower),
        Some("{0.0.0.00000000}.{1b2c3d4e-0000-0000-0000-000000000001}")
    );
}

#[test]
fn unwrap_rejects_empty_and_foreign_text() {
    assert_eq!(unwrap_render_id(""), None);
    assert_eq!(unwrap_render_id("{0.0.0.00000000}.{abc}"), None);
}

#[test]
fn unwrap_rejects_a_capture_id() {
    let capture = r"\\?\SWD#MMDEVAPI#{0.0.1.00000000}.{abc}#{2eef81be-33fa-4800-9670-1cd474972c3f}";
    assert_eq!(unwrap_render_id(capture), None);
}

#[test]
fn unwrap_rejects_a_wrapper_around_nothing() {
    let bare = r"\\?\SWD#MMDEVAPI##{e6327cad-dcec-4949-ae8a-991e976a79d2}";
    assert_eq!(unwrap_render_id(bare), None);
}

#[test]
fn unwrap_survives_multibyte_text_at_the_cut() {
    let odd = "\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}";
    assert_eq!(unwrap_render_id(odd), None);
}

#[test]
fn factory_iid_switches_at_build_21390() {
    assert!(!factory_iid_is_21h2(21389));
    assert!(factory_iid_is_21h2(21390));
    assert!(factory_iid_is_21h2(26300));
}

#[test]
fn the_self_check_waits_for_a_process_with_a_session() {
    assert_eq!(session_check(&[]), None);
}

#[test]
fn one_answered_read_proves_the_factory() {
    assert_eq!(session_check(&[false, true]), Some(true));
}

#[test]
fn every_read_failing_on_sessions_keeps_routing_off() {
    assert_eq!(session_check(&[false, false]), Some(false));
}

use super::*;

fn at(x: f64, y: f64) -> Sample {
    Sample {
        at: Some((x, y)),
        left: false,
        ctrl: false,
        move_size: false,
    }
}

fn out() -> Sample {
    Sample {
        at: None,
        left: false,
        ctrl: false,
        move_size: false,
    }
}

fn ready_gate() -> Gate {
    let mut g = Gate::new();
    g.on_sample(at(10.0, 10.0), 0);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 300),
        GateState::Ready(Why::Rest)
    );
    g
}

#[test]
fn a_pass_by_stays_through() {
    let mut g = Gate::new();
    assert_eq!(g.on_sample(at(10.0, 10.0), 0), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 100), GateState::Through);
    assert_eq!(g.on_sample(out(), 150), GateState::Through);
}

#[test]
fn a_rest_turns_ready() {
    let mut g = Gate::new();
    assert_eq!(g.on_sample(at(10.0, 10.0), 0), GateState::Through);
    assert_eq!(g.on_sample(at(11.0, 10.0), 199), GateState::Through);
    assert_eq!(
        g.on_sample(at(11.0, 10.0), 200),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn jitter_past_the_slop_restarts() {
    let mut g = Gate::new();
    assert_eq!(g.on_sample(at(10.0, 10.0), 0), GateState::Through);
    assert_eq!(g.on_sample(at(15.0, 10.0), 200), GateState::Through);
    assert_eq!(g.on_sample(at(15.0, 10.0), 399), GateState::Through);
    assert_eq!(
        g.on_sample(at(15.0, 10.0), 400),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn ready_holds_while_moving_inside() {
    let mut g = ready_gate();
    assert_eq!(
        g.on_sample(at(60.0, 10.0), 400),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn leaving_ends_ready() {
    let mut g = ready_gate();
    assert_eq!(g.on_sample(out(), 400), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 500), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 699), GateState::Through);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 700),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn ctrl_is_ready_at_once() {
    let mut g = Gate::new();
    let s = Sample {
        ctrl: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(s, 0), GateState::Ready(Why::Ctrl));
}

#[test]
fn ctrl_released_early_goes_through() {
    let ctrl = Sample {
        ctrl: true,
        ..at(10.0, 10.0)
    };
    let mut g = Gate::new();
    assert_eq!(g.on_sample(ctrl, 0), GateState::Ready(Why::Ctrl));
    assert_eq!(g.on_sample(at(10.0, 10.0), 100), GateState::Through);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 300),
        GateState::Ready(Why::Rest)
    );

    let mut g = Gate::new();
    assert_eq!(g.on_sample(ctrl, 0), GateState::Ready(Why::Ctrl));
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 350),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn button_down_never_rests() {
    let mut g = Gate::new();
    let s = Sample {
        left: true,
        move_size: true,
        ..at(10.0, 10.0)
    };
    for t in (0..=1000).step_by(100) {
        assert_eq!(g.on_sample(s, t), GateState::Through);
    }
}

fn held_out() -> Sample {
    Sample {
        left: true,
        ..out()
    }
}

#[test]
fn a_button_held_onto_the_shape_is_drag() {
    let mut g = Gate::new();
    g.on_sample(held_out(), 0);
    let s = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    let st = g.on_sample(s, 10);
    assert_eq!(st, GateState::Drag);
    assert!(st.takes_input());
    assert!(!st.cue());
}

#[test]
fn a_press_begun_on_the_shape_stays_through() {
    let mut g = Gate::new();
    g.on_sample(at(10.0, 10.0), 0);
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    for t in (10..=400).step_by(10) {
        assert_eq!(g.on_sample(down, t), GateState::Through);
    }
}

#[test]
fn a_drag_keeps_the_pointer_wherever_it_moves_on_the_shape() {
    let mut g = Gate::new();
    g.on_sample(held_out(), 0);
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(down, 10), GateState::Drag);
    let moved = Sample {
        left: true,
        ..at(60.0, 10.0)
    };
    assert_eq!(g.on_sample(moved, 20), GateState::Drag);
}

#[test]
fn a_drag_that_leaves_and_comes_back_held_is_drag_again() {
    let mut g = Gate::new();
    g.on_sample(held_out(), 0);
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(down, 10), GateState::Drag);
    assert_eq!(g.on_sample(held_out(), 20), GateState::Through);
    assert_eq!(g.on_sample(down, 30), GateState::Drag);
}

#[test]
fn a_press_through_the_shape_and_out_and_back_is_drag() {
    let mut g = Gate::new();
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(down, 0), GateState::Through);
    g.on_sample(held_out(), 10);
    assert_eq!(g.on_sample(down, 20), GateState::Drag);
}

#[test]
fn ctrl_does_not_count_while_the_button_is_down() {
    let mut g = Gate::new();
    g.on_sample(held_out(), 0);
    let s = Sample {
        left: true,
        ctrl: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(s, 10), GateState::Drag);
}

#[test]
fn release_starts_a_fresh_rest() {
    let mut g = Gate::new();
    g.on_sample(held_out(), 0);
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    for t in (0..=400).step_by(100) {
        assert_eq!(g.on_sample(down, t), GateState::Drag);
    }
    assert_eq!(g.on_sample(at(10.0, 10.0), 400), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 599), GateState::Through);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 600),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn a_press_begun_ready_holds_until_release() {
    let mut g = ready_gate();
    let down = Sample {
        left: true,
        ..at(10.0, 10.0)
    };
    assert_eq!(g.on_sample(down, 400), GateState::Ready(Why::Rest));
    let away = Sample {
        left: true,
        ..out()
    };
    assert_eq!(g.on_sample(away, 450), GateState::Ready(Why::Rest));
    assert_eq!(g.on_sample(out(), 500), GateState::Through);
}

#[test]
fn a_changing_shape_keeps_the_rest() {
    let mut g = Gate::new();
    g.on_sample(at(10.0, 10.0), 0);
    assert_eq!(
        g.on_sample(at(13.0, 10.0), 300),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn reset_forgets_everything() {
    let mut g = ready_gate();
    assert_eq!(g.reset(), GateState::Through);
    assert_eq!(g.state(), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 400), GateState::Through);
    assert_eq!(g.on_sample(at(10.0, 10.0), 599), GateState::Through);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 600),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn gate_line_names_both_ends() {
    assert_eq!(
        gate_line(GateState::Through, GateState::Ready(Why::Rest)),
        "gate: through -> ready (rest)"
    );
    assert_eq!(
        gate_line(GateState::Ready(Why::Ctrl), GateState::Through),
        "gate: ready (ctrl) -> through"
    );
    assert_eq!(
        gate_line(GateState::Through, GateState::Drag),
        "gate: through -> drag"
    );
}

#[test]
fn rest_time_follows_the_setter() {
    let mut g = Gate::new();
    assert_eq!(g.rest_ms(), REST_MS);
    g.set_rest_ms(700);
    g.on_sample(at(10.0, 10.0), 0);
    assert_eq!(g.on_sample(at(10.0, 10.0), 699), GateState::Through);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 700),
        GateState::Ready(Why::Rest)
    );
    let mut g = Gate::new();
    g.set_rest_ms(100);
    g.on_sample(at(10.0, 10.0), 0);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 100),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn a_shorter_rest_applies_mid_rest() {
    let mut g = Gate::new();
    g.set_rest_ms(700);
    g.on_sample(at(10.0, 10.0), 0);
    assert_eq!(g.on_sample(at(10.0, 10.0), 300), GateState::Through);
    g.set_rest_ms(100);
    assert_eq!(
        g.on_sample(at(10.0, 10.0), 300),
        GateState::Ready(Why::Rest)
    );
}

#[test]
fn waited_counts_from_the_rest_start() {
    let mut g = Gate::new();
    assert_eq!(g.waited(50), None);
    g.on_sample(at(10.0, 10.0), 40);
    assert_eq!(g.waited(250), Some(210));
    g.on_sample(out(), 260);
    assert_eq!(g.waited(300), None);
}

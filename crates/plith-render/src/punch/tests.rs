use super::*;

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
}

#[test]
fn holes_along_horizontal_and_vertical() {
    // 100 by 2: diameter min(3, 2 + 1) = 3, 20 holes, row centred (22.5 .. 117.5 at y 71).
    let h: Vec<Hole> = holes_along(rect(20.0, 70.0, 100.0, 2.0), PITCH).collect();
    assert_eq!(h.len(), 20);
    close(h[0].0, 22.5);
    close(h[19].0, 117.5);
    for (i, hole) in h.iter().enumerate() {
        close(hole.1, 71.0);
        close(hole.2, 1.5);
        if i > 0 {
            close(hole.0 - h[i - 1].0, 5.0);
        }
    }
    // The row is centred in the long axis: equal margins either side.
    close(h[0].0 - 20.0, 120.0 - h[19].0);
    // 2 by 40 runs down: the same rule on y, centred on x.
    let v: Vec<Hole> = holes_along(rect(10.0, 0.0, 2.0, 40.0), PITCH).collect();
    assert_eq!(v.len(), 8);
    close(v[0].1, 2.5);
    close(v[7].1, 37.5);
    assert!(v.iter().all(|hole| (hole.0 - 11.0).abs() < 1e-9));
}

#[test]
fn diameter_follows_the_thickness() {
    // 1 DIP thick: 2 DIP holes; 0 thick: 1; 10 thick: still 3.
    for (thickness, radius) in [(1.0, 1.0), (0.0, 0.5), (10.0, 1.5)] {
        let first = holes_along(rect(0.0, 0.0, 50.0, thickness), PITCH).next();
        close(first.expect("a hole").2, radius);
    }
    // A shape shorter than one hole has none; one just wide enough has one.
    assert_eq!(holes_along(rect(0.0, 0.0, 2.9, 2.0), PITCH).count(), 0);
    assert_eq!(holes_along(rect(0.0, 0.0, 3.0, 2.0), PITCH).count(), 1);
    assert_eq!(holes_along(rect(0.0, 0.0, 8.0, 2.0), PITCH).count(), 2);
    assert_eq!(holes_along(rect(0.0, 0.0, 7.9, 2.0), PITCH).count(), 1);
    // Degenerate input draws nothing.
    assert_eq!(holes_along(rect(0.0, 0.0, f64::NAN, 2.0), PITCH).count(), 0);
    assert_eq!(holes_along(rect(0.0, 0.0, 50.0, 2.0), 0.0).count(), 0);
}

#[test]
fn a_segment_runs_its_holes_along_its_direction() {
    let h: Vec<Hole> = holes_between((0.0, 10.0), (0.0, 30.0), 2.0, PITCH).collect();
    assert_eq!(h.len(), 4);
    close(h[0].1, 12.5);
    close(h[3].1, 27.5);
    assert!(h.iter().all(|hole| hole.0.abs() < 1e-9));
    assert_eq!(holes_between((5.0, 5.0), (5.0, 5.0), 2.0, PITCH).count(), 0);
    // A diagonal of length 50 keeps the 5 DIP pitch along itself.
    let d: Vec<Hole> = holes_between((0.0, 0.0), (30.0, 40.0), 2.0, PITCH).collect();
    close((d[1].0 - d[0].0).hypot(d[1].1 - d[0].1), 5.0);
}

#[test]
fn a_station_hole_is_six_across() {
    let (x, y, r) = station_hole(240.0, 60.0);
    close(x, 240.0);
    close(y, 60.0);
    close(r * 2.0, 6.0);
}

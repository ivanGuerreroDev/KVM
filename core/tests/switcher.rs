use sidehop_core::switcher::{Motion, Rect, Side, Size, Switcher};

const LOCAL: Rect = Rect { left: 0, top: 0, right: 1000, bottom: 500 };
const REMOTE: Size = Size { width: 2000, height: 1000 };

fn on(side: Side) -> Switcher {
    Switcher::new(LOCAL, REMOTE, side)
}

#[test]
fn moving_inside_the_local_screen_stays_local() {
    let (next, motion) = on(Side::Right).on_motion((400, 200), (5, 5), false);
    assert_eq!(motion, Motion::Stay);
    assert!(!next.is_remote());
}

#[test]
fn pushing_against_the_shared_edge_enters_at_the_scaled_position() {
    let cases = [
        (Side::Right, (999, 250), (3, 0), (0, 500)),
        (Side::Left, (0, 250), (-3, 0), (1999, 500)),
        (Side::Top, (500, 0), (0, -3), (1000, 999)),
        (Side::Bottom, (500, 499), (0, 3), (1000, 0)),
    ];
    for (side, at, delta, (x, y)) in cases {
        let (next, motion) = on(side).on_motion(at, delta, false);
        assert_eq!(motion, Motion::Enter { x, y }, "{side:?}");
        assert!(next.is_remote());
    }
}

#[test]
fn touching_the_edge_without_pushing_does_not_switch() {
    let (next, motion) = on(Side::Right).on_motion((999, 250), (0, 4), false);
    assert_eq!(motion, Motion::Stay);
    assert!(!next.is_remote());
}

#[test]
fn a_drag_never_changes_screen() {
    let (next, motion) = on(Side::Right).on_motion((999, 250), (9, 0), true);
    assert_eq!(motion, Motion::Stay);
    assert!(!next.is_remote());

    let (remote, _) = on(Side::Right).on_motion((999, 250), (9, 0), false);
    let (still_remote, motion) = remote.on_motion((999, 250), (-50, 0), true);
    assert_eq!(motion, Motion::Move { x: 0, y: 500 });
    assert!(still_remote.is_remote());
}

#[test]
fn remote_motion_accumulates_and_is_clamped() {
    let (remote, _) = on(Side::Right).on_motion((999, 250), (9, 0), false);
    let (remote, motion) = remote.on_motion((999, 250), (10, -20), false);
    assert_eq!(motion, Motion::Move { x: 10, y: 480 });
    let (_, motion) = remote.on_motion((999, 250), (i32::MAX, i32::MAX), false);
    assert_eq!(motion, Motion::Move { x: 1999, y: 999 });
}

#[test]
fn crossing_back_returns_inside_the_local_screen() {
    for (side, at, out, back) in [
        (Side::Right, (999, 250), (5, 0), (-5, 0)),
        (Side::Left, (0, 250), (-5, 0), (5, 0)),
        (Side::Top, (500, 0), (0, -5), (0, 5)),
        (Side::Bottom, (500, 499), (0, 5), (0, -5)),
    ] {
        let (remote, _) = on(side).on_motion(at, out, false);
        let (local, motion) = remote.on_motion(at, back, false);
        assert!(!local.is_remote(), "{side:?}");
        let Motion::Return { x, y } = motion else { panic!("{side:?}: {motion:?}") };
        assert!((0..1000).contains(&x) && (0..500).contains(&y));
        // Landing on the edge itself is fine, but resting there must not switch again.
        assert_eq!(local.on_motion((x, y), (0, 0), false).1, Motion::Stay);
    }
}

#[test]
fn local_screens_may_start_at_negative_coordinates() {
    let local = Rect { left: -1000, top: -500, right: 0, bottom: 0 };
    let (_, motion) = Switcher::new(local, REMOTE, Side::Right).on_motion((-1, -250), (2, 0), false);
    assert_eq!(motion, Motion::Enter { x: 0, y: 500 });
}

#[test]
fn a_forced_return_lands_next_to_the_shared_edge() {
    let (remote, _) = on(Side::Right).on_motion((999, 250), (5, 0), false);
    let (local, motion) = remote.force_local();
    assert_eq!(motion, Motion::Return { x: 999, y: 250 });
    assert!(!local.is_remote());
    assert_eq!(local.force_local().1, Motion::Stay);
}

#[test]
fn extreme_inputs_never_panic() {
    let extremes = [i32::MIN, -1, 0, 1, i32::MAX];
    let odd = Rect { left: i32::MIN, top: 5, right: i32::MAX, bottom: 5 };
    for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
        for local in [LOCAL, odd] {
            let mut switcher = Switcher::new(local, REMOTE, side);
            for a in extremes {
                for b in extremes {
                    switcher = switcher.on_motion((a, b), (b, a), false).0;
                    switcher = switcher.on_motion((b, a), (a, b), true).0;
                }
            }
        }
    }
}

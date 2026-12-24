use sidehop_core::inputs::{HeldInputs, Input, InputRouter, Target};

const KEY_A: Input = Input::Key(0);
const LEFT_BUTTON: Input = Input::Button(0);

#[test]
fn a_release_follows_its_press_across_a_switch() {
    let (router, target) = InputRouter::default().route(KEY_A, true, Target::Local);
    assert_eq!(target, Target::Local);
    // The pointer moved to the other Mac while the key was down.
    let (router, target) = router.route(KEY_A, false, Target::Remote);
    assert_eq!(target, Target::Local);
    let (_, target) = router.route(KEY_A, true, Target::Remote);
    assert_eq!(target, Target::Remote);
}

#[test]
fn auto_repeat_keeps_the_first_target() {
    let (router, _) = InputRouter::default().route(KEY_A, true, Target::Remote);
    let (router, target) = router.route(KEY_A, true, Target::Local);
    assert_eq!(target, Target::Remote);
    let (_, target) = router.route(KEY_A, false, Target::Local);
    assert_eq!(target, Target::Remote);
}

#[test]
fn an_unmatched_release_goes_to_the_focused_side() {
    let (_, target) = InputRouter::default().route(KEY_A, false, Target::Remote);
    assert_eq!(target, Target::Remote);
}

#[test]
fn held_buttons_are_reported() {
    let (router, _) = InputRouter::default().route(LEFT_BUTTON, true, Target::Local);
    assert!(router.has_held_button());
    let (router, _) = router.route(LEFT_BUTTON, false, Target::Local);
    assert!(!router.has_held_button());
    let (router, _) = router.route(KEY_A, true, Target::Local);
    assert!(!router.has_held_button());
    assert!(router.is_held(KEY_A));
}

#[test]
fn held_inputs_lists_what_must_be_released() {
    let held = HeldInputs::default().update(KEY_A, true).update(LEFT_BUTTON, true).update(KEY_A, true);
    assert_eq!(held.items(), [KEY_A, LEFT_BUTTON]);
    let held = held.update(KEY_A, false);
    assert_eq!(held.items(), [LEFT_BUTTON]);
    assert!(held.update(LEFT_BUTTON, false).items().is_empty());
}

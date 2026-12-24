use sidehop_core::engine::{Captured, Cursor, Engine, Step};
use sidehop_core::protocol::Message;
use sidehop_core::switcher::{Rect, Side, Size, Switcher};

const EDGE: Captured = Captured::Motion { at: (999, 250), delta: (4, 0) };

fn connected() -> Engine {
    let local = Rect { left: 0, top: 0, right: 1000, bottom: 500 };
    let remote = Size { width: 1000, height: 500 };
    Engine::default().connect(Switcher::new(local, remote, Side::Right))
}

fn run(engine: Engine, events: &[Captured]) -> (Engine, Vec<Step>) {
    events.iter().fold((engine, Vec::new()), |(engine, steps), event| {
        let (engine, step) = engine.handle(*event);
        (engine, steps.into_iter().chain([step]).collect())
    })
}

fn key(code: u16, pressed: bool) -> Captured {
    Captured::Key { code, pressed }
}

fn button(pressed: bool) -> Captured {
    Captured::Button { button: 0, pressed, clicks: 1 }
}

#[test]
fn without_a_client_nothing_is_intercepted() {
    let (_, steps) = run(Engine::default(), &[EDGE, key(0, true), key(0, false), button(true)]);
    assert!(steps.iter().all(|step| *step == Step::pass()));
}

#[test]
fn entering_the_client_captures_the_cursor_and_forwards_input() {
    let (_, steps) = run(connected(), &[EDGE, key(0, true), Captured::Scroll { dx: 0, dy: 9 }]);
    let hide = Some(Cursor::Hide { x: 999, y: 250 });
    let entered = Step { message: Some(Message::Enter { x: 0, y: 250 }), consume: true, cursor: hide };
    assert_eq!(steps[0], entered);
    assert_eq!(steps[1].message, Some(Message::Key { code: 0, pressed: true }));
    assert_eq!(steps[2].message, Some(Message::Scroll { dx: 0, dy: 9 }));
    assert!(steps.iter().all(|step| step.consume));
}

#[test]
fn the_cursor_goes_back_to_where_it_left_on_each_motion() {
    // macOS moves the server's cursor with the mouse even though the event is hidden from the apps.
    let drifted = Captured::Motion { at: (990, 260), delta: (30, 10) };
    let (_, steps) = run(connected(), &[EDGE, drifted, key(0, true), drifted]);
    let hold = Some(Cursor::Hold { x: 999, y: 250 });
    assert_eq!(steps[1], Step { message: Some(Message::MouseMove { x: 30, y: 260 }), consume: true, cursor: hold });
    assert_eq!(steps[2].cursor, None);
    assert_eq!(steps[3].cursor, hold);
}

#[test]
fn crossing_back_shows_the_cursor() {
    let back = Captured::Motion { at: (999, 250), delta: (-9, 0) };
    let (engine, steps) = run(connected(), &[EDGE, back]);
    assert_eq!(steps[1].message, Some(Message::Leave));
    assert_eq!(steps[1].cursor, Some(Cursor::Show { x: 999, y: 250 }));
    assert_eq!(engine.handle(key(0, true)).1, Step::pass());
}

#[test]
fn a_key_held_while_switching_is_released_where_it_was_pressed() {
    let (_, steps) = run(connected(), &[key(0, true), EDGE, key(0, false)]);
    assert_eq!(steps[2], Step::pass());
}

#[test]
fn a_local_drag_does_not_leave_the_server() {
    let (engine, steps) = run(connected(), &[button(true), EDGE]);
    assert_eq!(steps[1], Step::pass());
    let (_, steps) = run(engine, &[button(false), EDGE]);
    assert_eq!(steps[1].cursor, Some(Cursor::Hide { x: 999, y: 250 }));
}

#[test]
fn the_emergency_shortcut_always_brings_the_pointer_back() {
    let (engine, _) = run(connected(), &[EDGE, key(59, true), key(58, true), key(55, true)]);
    let (engine, step) = engine.handle(key(53, true));
    assert_eq!(step.message, Some(Message::Leave));
    assert_eq!(step.cursor, Some(Cursor::Show { x: 999, y: 250 }));
    assert!(step.consume);
    // The client got these presses, so it gets their releases too.
    let (engine, step) = engine.handle(key(59, false));
    assert_eq!(step.message, Some(Message::Key { code: 59, pressed: false }));
    assert_eq!(engine.handle(key(0, true)).1, Step::pass());
}

#[test]
fn escape_without_the_modifiers_is_just_a_key() {
    let (_, steps) = run(connected(), &[EDGE, key(59, true), key(53, true)]);
    assert_eq!(steps[2].message, Some(Message::Key { code: 53, pressed: true }));
}

#[test]
fn losing_the_client_shows_the_cursor() {
    let (engine, _) = run(connected(), &[EDGE, key(0, true)]);
    let (engine, cursor) = engine.disconnect();
    assert_eq!(cursor, Some(Cursor::Show { x: 999, y: 250 }));
    // The server never saw this press, so it must not see a lone release.
    let (engine, step) = engine.handle(key(0, false));
    assert_eq!(step, Step { message: None, consume: true, cursor: None });
    assert_eq!(engine.handle(key(0, true)).1, Step::pass());
    assert_eq!(connected().disconnect().1, None);
}

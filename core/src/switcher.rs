//! Decides which Mac has the pointer, from the pointer's motion alone.

/// The server's desktop, in global points. `right` and `bottom` are exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// The client's screen, whose origin is its top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// The side of the server's desktop where the client's screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// What a motion means for the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// The pointer stays on the server.
    Stay,
    /// The pointer enters the client at this position.
    Enter { x: i32, y: i32 },
    /// The pointer moves within the client to this position.
    Move { x: i32, y: i32 },
    /// The pointer goes back to this position on the server.
    Return { x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Local,
    Remote { x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switcher {
    local: Rect,
    remote: Size,
    side: Side,
    focus: Focus,
}

impl Switcher {
    pub fn new(local: Rect, remote: Size, side: Side) -> Switcher {
        Switcher { local, remote, side, focus: Focus::Local }
    }

    pub fn is_remote(&self) -> bool {
        matches!(self.focus, Focus::Remote { .. })
    }

    /// `at` is the pointer's position on the server and `delta` is how far the mouse moved.
    /// While `is_dragging`, the pointer can't change screen.
    pub fn on_motion(self, at: (i32, i32), delta: (i32, i32), is_dragging: bool) -> (Switcher, Motion) {
        match self.focus {
            Focus::Local if !is_dragging && self.is_pushing_out(at, delta) => self.enter(at),
            Focus::Local => (self, Motion::Stay),
            Focus::Remote { x, y } => {
                let to = (i64::from(x) + i64::from(delta.0), i64::from(y) + i64::from(delta.1));
                if !is_dragging && self.is_past_entry_edge(to) {
                    self.go_back(to)
                } else {
                    let (x, y) = self.clamp_remote(to);
                    (self.with_focus(Focus::Remote { x, y }), Motion::Move { x, y })
                }
            }
        }
    }

    /// Brings the pointer back at once, as when the connection drops.
    pub fn force_local(self) -> (Switcher, Motion) {
        match self.focus {
            Focus::Local => (self, Motion::Stay),
            Focus::Remote { x, y } => self.go_back((i64::from(x), i64::from(y))),
        }
    }

    fn with_focus(self, focus: Focus) -> Switcher {
        Switcher { focus, ..self }
    }

    fn is_pushing_out(&self, at: (i32, i32), delta: (i32, i32)) -> bool {
        match self.side {
            Side::Left => at.0 <= self.local.left && delta.0 < 0,
            Side::Right => at.0 >= self.local.right.saturating_sub(1) && delta.0 > 0,
            Side::Top => at.1 <= self.local.top && delta.1 < 0,
            Side::Bottom => at.1 >= self.local.bottom.saturating_sub(1) && delta.1 > 0,
        }
    }

    fn is_past_entry_edge(&self, to: (i64, i64)) -> bool {
        match self.side {
            Side::Left => to.0 >= i64::from(self.remote.width),
            Side::Right => to.0 < 0,
            Side::Top => to.1 >= i64::from(self.remote.height),
            Side::Bottom => to.1 < 0,
        }
    }

    fn enter(self, at: (i32, i32)) -> (Switcher, Motion) {
        let (width, height) = (i64::from(self.remote.width), i64::from(self.remote.height));
        let along_x = scale(offset(at.0, self.local.left), self.local_width(), width);
        let along_y = scale(offset(at.1, self.local.top), self.local_height(), height);
        let to = match self.side {
            Side::Left => (width - 1, along_y),
            Side::Right => (0, along_y),
            Side::Top => (along_x, height - 1),
            Side::Bottom => (along_x, 0),
        };
        let (x, y) = self.clamp_remote(to);
        (self.with_focus(Focus::Remote { x, y }), Motion::Enter { x, y })
    }

    fn go_back(self, from: (i64, i64)) -> (Switcher, Motion) {
        let (left, top) = (i64::from(self.local.left), i64::from(self.local.top));
        let (right, bottom) = (i64::from(self.local.right) - 1, i64::from(self.local.bottom) - 1);
        let along_x = left + scale(from.0, i64::from(self.remote.width), self.local_width());
        let along_y = top + scale(from.1, i64::from(self.remote.height), self.local_height());
        let (x, y) = match self.side {
            Side::Left => (left, along_y),
            Side::Right => (right, along_y),
            Side::Top => (along_x, top),
            Side::Bottom => (along_x, bottom),
        };
        let motion = Motion::Return { x: to_i32(clamp(x, left, right)), y: to_i32(clamp(y, top, bottom)) };
        (self.with_focus(Focus::Local), motion)
    }

    fn clamp_remote(&self, at: (i64, i64)) -> (i32, i32) {
        let x = clamp(at.0, 0, i64::from(self.remote.width) - 1);
        let y = clamp(at.1, 0, i64::from(self.remote.height) - 1);
        (to_i32(x), to_i32(y))
    }

    fn local_width(&self) -> i64 {
        offset(self.local.right, self.local.left)
    }

    fn local_height(&self) -> i64 {
        offset(self.local.bottom, self.local.top)
    }
}

fn offset(value: i32, origin: i32) -> i64 {
    i64::from(value) - i64::from(origin)
}

/// Maps a position on an edge of length `from` to one of length `to`.
fn scale(position: i64, from: i64, to: i64) -> i64 {
    if from <= 0 { 0 } else { position.saturating_mul(to) / from }
}

/// Unlike `Ord::clamp`, this doesn't panic if the range is empty.
fn clamp(value: i64, low: i64, high: i64) -> i64 {
    if value > high && high >= low {
        high
    } else if value < low || high < low {
        low
    } else {
        value
    }
}

fn to_i32(value: i64) -> i32 {
    clamp(value, i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

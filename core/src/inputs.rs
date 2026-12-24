//! Tracks which keys and buttons are down, so that none is left stuck on either Mac.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Key(u16),
    Button(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Local,
    Remote,
}

/// Sends each release to the Mac that got the press, even if the pointer has changed screen since.
#[derive(Debug, Clone, Default)]
pub struct InputRouter {
    held: Vec<(Input, Target)>,
}

impl InputRouter {
    pub fn route(self, input: Input, is_pressed: bool, focus: Target) -> (InputRouter, Target) {
        let owner = self.owner(input);
        let target = owner.unwrap_or(focus);
        if is_pressed && owner.is_some() {
            return (self, target);
        }
        let mut held = without(self.held, input);
        if is_pressed {
            held.push((input, target));
        }
        (InputRouter { held }, target)
    }

    pub fn is_held(&self, input: Input) -> bool {
        self.owner(input).is_some()
    }

    pub fn has_held_button(&self) -> bool {
        for (input, _) in &self.held {
            if matches!(input, Input::Button(_)) {
                return true;
            }
        }
        false
    }

    fn owner(&self, input: Input) -> Option<Target> {
        for (held, target) in &self.held {
            if *held == input {
                return Some(*target);
            }
        }
        None
    }
}

fn without(held: Vec<(Input, Target)>, input: Input) -> Vec<(Input, Target)> {
    let mut kept = Vec::new();
    for entry in held {
        if entry.0 != input {
            kept.push(entry);
        }
    }
    kept
}

/// What the client holds down for the server, to release if the connection drops.
#[derive(Debug, Clone, Default)]
pub struct HeldInputs {
    items: Vec<Input>,
}

impl HeldInputs {
    pub fn update(self, input: Input, is_pressed: bool) -> HeldInputs {
        let mut items = Vec::new();
        let mut is_known = false;
        for item in self.items {
            if item != input {
                items.push(item);
            } else if is_pressed {
                items.push(item);
                is_known = true;
            }
        }
        if is_pressed && !is_known {
            items.push(input);
        }
        HeldInputs { items }
    }

    pub fn items(&self) -> &[Input] {
        &self.items
    }
}

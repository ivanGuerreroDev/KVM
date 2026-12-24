//! macOS reports a modifier key as a change of flags, without saying if it went down or up.

pub const SHIFT: u64 = 0x0002_0000;
pub const CONTROL: u64 = 0x0004_0000;
pub const OPTION: u64 = 0x0008_0000;
pub const COMMAND: u64 = 0x0010_0000;
pub const FUNCTION: u64 = 0x0080_0000;

struct Modifier {
    code: u16,
    /// Set while any key of this kind is down.
    flag: u64,
    /// Set while this very key is down, from IOKit's `IOLLEvent.h`.
    device_flag: u64,
}

const fn modifier(code: u16, flag: u64, device_flag: u64) -> Modifier {
    Modifier { code, flag, device_flag }
}

/// Caps Lock is left out, since each Mac keeps its own.
const MODIFIERS: [Modifier; 9] = [
    modifier(54, COMMAND, 0x10),
    modifier(55, COMMAND, 0x08),
    modifier(56, SHIFT, 0x02),
    modifier(60, SHIFT, 0x04),
    modifier(58, OPTION, 0x20),
    modifier(61, OPTION, 0x40),
    modifier(59, CONTROL, 0x01),
    modifier(62, CONTROL, 0x2000),
    modifier(63, FUNCTION, FUNCTION),
];

/// Whether the modifier `code` is down, or `None` if we don't share that key.
pub fn is_down(code: u16, flags: u64) -> Option<bool> {
    MODIFIERS.iter().find(|modifier| modifier.code == code).map(|modifier| flags & modifier.device_flag != 0)
}

/// The flags that an event needs while these keys are down.
pub fn flags_of(codes: impl Iterator<Item = u16>) -> u64 {
    codes
        .filter_map(|code| MODIFIERS.iter().find(|modifier| modifier.code == code))
        .fold(0, |flags, modifier| flags | modifier.flag | modifier.device_flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_keys_of_a_pair_are_told_apart() {
        let only_right = COMMAND | 0x10;
        assert_eq!(is_down(54, only_right), Some(true));
        assert_eq!(is_down(55, only_right), Some(false));
    }

    #[test]
    fn other_keys_are_not_modifiers() {
        assert_eq!(is_down(57, u64::MAX), None);
        assert_eq!(flags_of([0, 57].into_iter()), 0);
    }

    #[test]
    fn flags_agree_with_is_down() {
        for modifier in &MODIFIERS {
            let flags = flags_of([modifier.code].into_iter());
            assert_eq!(is_down(modifier.code, flags), Some(true));
        }
        assert_eq!(flags_of([55, 56].into_iter()), COMMAND | SHIFT | 0x08 | 0x02);
    }
}

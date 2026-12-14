//! Parse "Ctrl+Shift+D"-style hotkey strings into Win32 `RegisterHotKey` modifiers and
//! virtual-key codes. Platform-independent so it is unit-tested on every OS.
//!
//! Letters, digits and named keys have the same virtual key on every layout. A character key
//! such as `,` or `ö` sits in a different place on each, so the caller says where (`layout`:
//! `VkKeyScanW` on Windows).

use super::qt_keys::split;

pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;

/// Returns `(modifiers, virtual_key)`, or `None` if the string isn't a valid hotkey. `layout`
/// gives the virtual key of a character key, or `None` where the keyboard has none.
pub fn parse(s: &str, layout: &impl Fn(char) -> Option<u32>) -> Option<(u32, u32)> {
    let (names, key) = split(s);
    let mods = names.into_iter().try_fold(0, |mods, name| Some(mods | modifier(name)?))?;
    Some((mods, vk(&key.to_ascii_lowercase(), layout)?))
}

fn modifier(name: &str) -> Option<u32> {
    Some(match name.to_ascii_lowercase().as_str() {
        "ctrl" | "control" => MOD_CONTROL,
        "shift" => MOD_SHIFT,
        "alt" => MOD_ALT,
        "win" | "meta" | "super" => MOD_WIN,
        _ => return None,
    })
}

fn vk(k: &str, layout: &impl Fn(char) -> Option<u32>) -> Option<u32> {
    let b = k.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_alphanumeric()) {
        return Some(b[0].to_ascii_uppercase() as u32); // 'A'..'Z' and '0'..'9' are their VKs
    }
    if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=24).contains(&n).then_some(0x6F + n); // F1 = 0x70
    }
    if let Some(n) = k.strip_prefix("num").and_then(|n| n.parse::<u32>().ok()) {
        return (n <= 9).then_some(0x60 + n);
    }
    Some(match k {
        "space" => 0x20,
        "tab" => 0x09,
        "enter" | "return" => 0x0D,
        "esc" | "escape" => 0x1B,
        "backspace" => 0x08,
        "insert" | "ins" => 0x2D,
        "delete" | "del" => 0x2E,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdown" => 0x22,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "pause" => 0x13,
        "print" => 0x2C,
        // The key left of 1 on US keyboards, as configs before recorded keys name it.
        "`" | "backquote" => 0xC0,
        _ => {
            let mut chars = k.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else {
                return None;
            };
            return layout(c);
        }
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Where a Swedish keyboard has `,`, `+` and `ö` (VK_OEM_COMMA, VK_OEM_PLUS, VK_OEM_3).
    pub fn swedish(c: char) -> Option<u32> {
        match c {
            ',' => Some(0xBC),
            '+' => Some(0xBB),
            'ö' | 'Ö' => Some(0xC0),
            _ => None,
        }
    }

    #[test]
    fn parses_hotkeys() {
        let parse = |s| parse(s, &swedish);
        assert_eq!(parse("Ctrl+D"), Some((MOD_CONTROL, 'D' as u32)));
        assert_eq!(parse("ctrl + shift + f7"), Some((MOD_CONTROL | MOD_SHIFT, 0x76)));
        assert_eq!(parse("Alt+W"), Some((MOD_ALT, 'W' as u32)));
        assert_eq!(parse("F12"), Some((0, 0x7B)));
        assert_eq!(parse("F24"), Some((0, 0x87)));
        assert_eq!(parse("Ctrl+Space"), Some((MOD_CONTROL, 0x20)));
        assert_eq!(parse("Ctrl+1"), Some((MOD_CONTROL, '1' as u32)));
        assert_eq!(parse(""), None);
        assert_eq!(parse("Ctrl"), None);
        assert_eq!(parse("Ctrl+D+E"), None);
        assert_eq!(parse("Ctrl+F25"), None);
        assert_eq!(parse("Ctrl+Bogus"), None);
    }

    #[test]
    fn character_keys_are_where_the_layout_has_them() {
        assert_eq!(parse("Ctrl+,", &swedish), Some((MOD_CONTROL, 0xBC)));
        assert_eq!(parse("Alt+Ö", &swedish), Some((MOD_ALT, 0xC0)));
        assert_eq!(parse("Ctrl++", &swedish), Some((MOD_CONTROL, 0xBB)), "the + key");
        assert_eq!(parse("Ctrl+", &swedish), None, "no key");
        assert_eq!(parse("Ctrl+;", &swedish), None, "no such key on the keyboard");
        assert_eq!(parse("Ctrl+`", &swedish), Some((MOD_CONTROL, 0xC0)), "as saved before keys were recorded");
    }
}

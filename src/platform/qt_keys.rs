//! Qt key combinations (`Qt::CTRL | Qt::Key_D` = 0x04000044), as QML key events give them and
//! kglobalaccel stores them, and how they read: "Ctrl+D", the notation Settings shows and
//! `[hyprland.keys]` and Windows' `[shortcuts]` keep.

const SHIFT: i32 = 0x0200_0000;
const CTRL: i32 = 0x0400_0000;
const ALT: i32 = 0x0800_0000;
const META: i32 = 0x1000_0000;
const KEYPAD: i32 = 0x2000_0000;

/// "Meta+Ctrl+Alt+Shift+F7"-style text for a Qt key combination, like KDE shows it, or empty for
/// none (0).
pub fn key_text(combo: i32) -> String {
    if combo == 0 {
        return String::new();
    }
    let mut parts: Vec<String> = [(META, "Meta"), (CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, "Shift")]
        .iter()
        .filter(|(m, _)| combo & m != 0)
        .map(|(_, n)| n.to_string())
        .collect();
    let key = combo & !(SHIFT | CTRL | ALT | META | KEYPAD);
    let name = match key {
        0x20 => "Space".to_string(),
        // A keypad digit is a key of its own, not the 5 above the letters.
        0x30..=0x39 if combo & KEYPAD != 0 => format!("Num{}", key - 0x30),
        0x21..=0x7e => (key as u8 as char).to_ascii_uppercase().to_string(),
        // Latin-1 letters (0xd7 is ×), whose Qt keys are their upper-case code points:
        // Qt::Key_Odiaeresis is "Ö".
        0xc0..=0xde if key != 0xd7 => char::from(key as u8).to_string(),
        0x0100_0030..=0x0100_0052 => format!("F{}", key - 0x0100_0030 + 1),
        _ => match key {
            0x0100_0000 => "Esc",
            0x0100_0001 => "Tab",
            0x0100_0003 => "Backspace",
            0x0100_0004 => "Return",
            0x0100_0005 => "Enter",
            0x0100_0006 => "Ins",
            0x0100_0007 => "Del",
            0x0100_0008 => "Pause",
            0x0100_0009 => "Print",
            0x0100_0010 => "Home",
            0x0100_0011 => "End",
            0x0100_0012 => "Left",
            0x0100_0013 => "Up",
            0x0100_0014 => "Right",
            0x0100_0015 => "Down",
            0x0100_0016 => "PgUp",
            0x0100_0017 => "PgDown",
            _ => return format!("{}{:#x}", parts.iter().map(|p| format!("{p}+")).collect::<String>(), key),
        }
        .to_string(),
    };
    parts.push(name);
    parts.join("+")
}

/// The modifier names and the key of "Ctrl+Shift+F7"-style text, trimmed: (["Ctrl", "Shift"],
/// "F7"). The key can be the separator itself: "Ctrl++" is Ctrl and the + key.
pub fn split(text: &str) -> (Vec<&str>, &str) {
    let text = text.trim();
    let (mods, key) = match text.strip_suffix("++") {
        Some(mods) => (mods, "+"),
        None => text.rsplit_once('+').unwrap_or(("", text)),
    };
    let mods = if mods.trim().is_empty() { Vec::new() } else { mods.split('+').map(str::trim).collect() };
    (mods, key.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_combinations_read_like_kde() {
        assert_eq!(key_text(67108932), "Ctrl+D", "price check's default, as kglobalaccel returns it");
        assert_eq!(key_text(CTRL | SHIFT | 0x0100_0036), "Ctrl+Shift+F7");
        assert_eq!(key_text(META | ALT | 0x31), "Meta+Alt+1");
        assert_eq!(key_text(0x0100_0030), "F1");
        assert_eq!(key_text(CTRL | 0x20), "Ctrl+Space");
        assert_eq!(key_text(KEYPAD | 0x35), "Num5");
        assert_eq!(key_text(KEYPAD | 0x2b), "+", "the keypad's other keys read like the main ones");
        assert_eq!(key_text(CTRL | 0x2b), "Ctrl++");
        assert_eq!(key_text(ALT | 0xd6), "Alt+Ö", "a Swedish letter key");
        assert_eq!(key_text(CTRL | 0x2c), "Ctrl+,");
        assert_eq!(key_text(0), "", "none");
    }

    #[test]
    fn key_text_splits_into_modifiers_and_key() {
        assert_eq!(split("Ctrl+Shift+F7"), (vec!["Ctrl", "Shift"], "F7"));
        assert_eq!(split(" ctrl + d "), (vec!["ctrl"], "d"), "as typed in a config");
        assert_eq!(split("F12"), (vec![], "F12"));
        assert_eq!(split("Ctrl++"), (vec!["Ctrl"], "+"), "the + key");
        assert_eq!(split("Ctrl+"), (vec!["Ctrl"], ""), "no key");
    }
}

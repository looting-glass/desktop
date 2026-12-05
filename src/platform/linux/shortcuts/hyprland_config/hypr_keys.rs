//! Keys in Hyprland's terms: the modifier mask `hyprctl binds -j` reports and the key's xkb
//! name, from the "Ctrl+Shift+F7" text Settings records and `[hyprland.keys]` keeps.

/// A key combination as Hyprland binds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyprKeys {
    /// Hyprland's modifier bits (`SHIFT`, `CTRL`, …), as in `hyprctl binds -j`.
    pub modmask: u32,
    /// The xkb key name: "D", "F7", "space", "comma".
    pub key: String,
}

impl HyprKeys {
    /// The keys `text` names ("Ctrl+Shift+F7"), or None when Hyprland has no name for its key.
    pub fn parse(text: &str) -> Option<HyprKeys> {
        // "Ctrl++" is Ctrl and the plus key.
        let (mods, key) = match text.strip_suffix("++") {
            Some(mods) => (Some(mods), "+"),
            None => match text.rsplit_once('+') {
                Some((mods, key)) => (Some(mods), key),
                None => (None, text),
            },
        };
        let modmask = mods.into_iter().flat_map(|mods| mods.split('+')).try_fold(0, |mask, name| Some(mask | modifier(name)?))?;
        Some(HyprKeys { modmask, key: key_name(key)? })
    }

    /// "CTRL+SHIFT+F7", the notation `Syntax::bind` takes.
    pub fn trigger(&self) -> String {
        MODIFIERS
            .iter()
            .filter(|(bit, _)| self.modmask & bit != 0)
            .map(|(_, name)| *name)
            .chain([self.key.as_str()])
            .collect::<Vec<_>>()
            .join("+")
    }
}

// Hyprland's modifier bits.
const SHIFT: u32 = 1;
const CTRL: u32 = 4;
const ALT: u32 = 8;
const SUPER: u32 = 64;

/// The modifiers' bits and names, in the order a trigger lists them.
const MODIFIERS: [(u32, &str); 4] = [(SUPER, "SUPER"), (CTRL, "CTRL"), (ALT, "ALT"), (SHIFT, "SHIFT")];

/// The bit of a modifier as Settings writes it ("Ctrl"), or as `[shortcuts]` on Windows also
/// takes it ("Control", "Win").
fn modifier(name: &str) -> Option<u32> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "meta" | "super" | "win" => SUPER,
        "ctrl" | "control" => CTRL,
        "alt" => ALT,
        "shift" => SHIFT,
        _ => return None,
    })
}

/// The xkb name of a key as Settings writes it (`qt_keys::key_text`): "D", "F7", "PgUp", ",".
fn key_name(key: &str) -> Option<String> {
    let key = key.trim();
    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return if c.is_ascii_alphanumeric() { Some(c.to_ascii_uppercase().to_string()) } else { symbol_name(c).map(Into::into) };
    }
    if let Some(n) = key.strip_prefix(['F', 'f']).and_then(|n| n.parse::<u8>().ok()) {
        return (1..=24).contains(&n).then(|| format!("F{n}"));
    }
    let name = match key.to_ascii_lowercase().as_str() {
        "space" => "space",
        "esc" | "escape" => "Escape",
        "tab" => "Tab",
        "backspace" => "BackSpace",
        "return" => "Return",
        // Qt's Enter is the keypad's.
        "enter" => "KP_Enter",
        "ins" | "insert" => "Insert",
        "del" | "delete" => "Delete",
        "pause" => "Pause",
        "print" => "Print",
        "home" => "Home",
        "end" => "End",
        "left" => "Left",
        "up" => "Up",
        "right" => "Right",
        "down" => "Down",
        "pgup" | "pageup" => "Page_Up",
        "pgdown" | "pagedown" => "Page_Down",
        _ => return None,
    };
    Some(name.into())
}

/// The xkb name of a printable symbol key.
fn symbol_name(c: char) -> Option<&'static str> {
    Some(match c {
        '!' => "exclam",
        '"' => "quotedbl",
        '#' => "numbersign",
        '$' => "dollar",
        '%' => "percent",
        '&' => "ampersand",
        '\'' => "apostrophe",
        '(' => "parenleft",
        ')' => "parenright",
        '*' => "asterisk",
        '+' => "plus",
        ',' => "comma",
        '-' => "minus",
        '.' => "period",
        '/' => "slash",
        ':' => "colon",
        ';' => "semicolon",
        '<' => "less",
        '=' => "equal",
        '>' => "greater",
        '?' => "question",
        '@' => "at",
        '[' => "bracketleft",
        '\\' => "backslash",
        ']' => "bracketright",
        '^' => "asciicircum",
        '_' => "underscore",
        '`' => "grave",
        '{' => "braceleft",
        '|' => "bar",
        '}' => "braceright",
        '~' => "asciitilde",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> Option<(u32, String)> {
        HyprKeys::parse(text).map(|k| (k.modmask, k.key))
    }

    #[test]
    fn modifiers_become_hyprlands_mask() {
        // As `hyprctl binds -j` reports them: Shift 1, Ctrl 4, Alt 8, Super 64.
        assert_eq!(keys("Ctrl+D"), Some((4, "D".into())));
        assert_eq!(keys("Meta+Ctrl+Alt+Shift+F7"), Some((64 | 4 | 8 | 1, "F7".into())));
        assert_eq!(keys("F12"), Some((0, "F12".into())));
    }

    #[test]
    fn keys_get_their_xkb_names() {
        assert_eq!(keys("Ctrl+Space"), Some((4, "space".into())));
        assert_eq!(keys("Alt+PgUp"), Some((8, "Page_Up".into())));
        assert_eq!(keys("Esc"), Some((0, "Escape".into())));
        assert_eq!(keys("Ctrl+,"), Some((4, "comma".into())));
        assert_eq!(keys("Ctrl++"), Some((4, "plus".into())), "the key can be the separator");
        assert_eq!(keys("Ctrl+1"), Some((4, "1".into())));
    }

    #[test]
    fn keys_without_a_hyprland_name_are_refused() {
        for text in ["", "Ctrl", "Ctrl+0x1000060", "Ctrl+D+E", "Hyper+D"] {
            assert_eq!(keys(text), None, "{text:?}");
        }
    }

    #[test]
    fn triggers_spell_the_modifiers_the_hyprland_way() {
        assert_eq!(HyprKeys::parse("Meta+Ctrl+Shift+F7").unwrap().trigger(), "SUPER+CTRL+SHIFT+F7");
        assert_eq!(HyprKeys::parse("Ctrl+,").unwrap().trigger(), "CTRL+comma");
        assert_eq!(HyprKeys::parse("F1").unwrap().trigger(), "F1");
    }
}

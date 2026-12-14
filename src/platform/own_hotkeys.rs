//! Settings → Shortcuts where Looting Glass registers the hotkeys itself (Windows): how a recorded
//! Qt key combination reads, whether Windows can register it, which of our other shortcuts has it
//! already, and how Save writes it to `[shortcuts]`. Platform-independent, so `cargo test` reaches
//! it on every OS.

use super::ShortcutCheck;
use super::hotkey;
use super::qt_keys::key_text;
use crate::config::ShortcutsConfig;
use crate::shortcut_list::Shortcut;

/// How `key` (Qt's, 0 for none) reads for shortcut `id`, whether Windows can register it, and
/// which of the other `shortcuts` has it in `saved`. `layout` places character keys
/// (`hotkey::parse`).
pub fn check(id: &str, key: i32, saved: &ShortcutsConfig, shortcuts: &[Shortcut], layout: &impl Fn(char) -> Option<u32>) -> ShortcutCheck {
    let keys = key_text(key);
    let mut check = ShortcutCheck { id: id.into(), key, ..Default::default() };
    if key != 0 {
        match hotkey::parse(&keys, layout) {
            Some(combo) => {
                let holders: Vec<&str> = holders(combo, id, saved, shortcuts, layout).map(|s| s.description.as_str()).collect();
                check.conflict = holders.join(", ");
            }
            None => check.refused = format!("Windows has no hotkey for {keys}, so it can't be a shortcut."),
        }
    }
    ShortcutCheck { keys, ..check }
}

/// Give each shortcut in `recorded` (by id) its keys (Qt's, 0 for none) in `saved`, taking them
/// from any other shortcut that has them, as `check` warned.
pub fn assign(saved: &mut ShortcutsConfig, recorded: &[(String, i32)], shortcuts: &[Shortcut], layout: &impl Fn(char) -> Option<u32>) {
    for (id, key) in recorded {
        if !shortcuts.iter().any(|s| s.id == *id) {
            log::warn!("not setting keys for {id}, which is no longer a shortcut");
            continue;
        }
        let keys = key_text(*key);
        if let Some(combo) = hotkey::parse(&keys, layout) {
            let taken: Vec<String> = holders(combo, id, saved, shortcuts, layout).map(|s| s.id.clone()).collect();
            for other in taken {
                saved.set(&other, String::new());
            }
        }
        saved.set(id, keys);
    }
}

/// The shortcuts other than `id` whose keys in `saved` are `combo`, however they're spelled.
fn holders<'a>(
    combo: (u32, u32),
    id: &'a str,
    saved: &'a ShortcutsConfig,
    shortcuts: &'a [Shortcut],
    layout: &'a impl Fn(char) -> Option<u32>,
) -> impl Iterator<Item = &'a Shortcut> {
    shortcuts.iter().filter(move |s| s.id != id && hotkey::parse(&saved.keys(&s.id, s.default_keys), layout) == Some(combo))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::hotkey::tests::swedish;
    use crate::shortcut_list;

    // Qt's modifiers and keys, as `KeyButton` reports them.
    const SHIFT: i32 = 0x0200_0000;
    const CTRL: i32 = 0x0400_0000;
    const ALT: i32 = 0x0800_0000;
    const KEYPAD: i32 = 0x2000_0000;
    const KEY_L: i32 = 0x4c;
    const KEY_D: i32 = 0x44;
    const KEY_F7: i32 = 0x0100_0036;

    fn check(id: &str, key: i32, saved: &ShortcutsConfig) -> ShortcutCheck {
        super::check(id, key, saved, &shortcut_list::all(&[]), &swedish)
    }

    #[test]
    fn recorded_keys_save_as_the_text_the_hotkeys_are_registered_from() {
        // Each as Qt reports the press, and as `hotkey::parse` reads the saved text.
        let cases = [
            (ALT | KEY_L, "Alt+L", (hotkey::MOD_ALT, 'L' as u32)),
            (CTRL | SHIFT | KEY_F7, "Ctrl+Shift+F7", (hotkey::MOD_CONTROL | hotkey::MOD_SHIFT, 0x76)),
            (CTRL | 0x31, "Ctrl+1", (hotkey::MOD_CONTROL, '1' as u32)),
            (CTRL | 0x20, "Ctrl+Space", (hotkey::MOD_CONTROL, 0x20)),
            (0x0100_0016, "PgUp", (0, 0x21)),
            (0x0100_0006, "Ins", (0, 0x2D)),
            (CTRL | 0x2c, "Ctrl+,", (hotkey::MOD_CONTROL, 0xBC)),
            (ALT | 0xd6, "Alt+Ö", (hotkey::MOD_ALT, 0xC0)),
            (CTRL | 0x2b, "Ctrl++", (hotkey::MOD_CONTROL, 0xBB)),
            (KEYPAD | 0x35, "Num5", (0, 0x65)),
            (0x0100_0047, "F24", (0, 0x87)),
            (SHIFT | 0x0100_0007, "Shift+Del", (hotkey::MOD_SHIFT, 0x2E)),
            (ALT | 0x0100_0012, "Alt+Left", (hotkey::MOD_ALT, 0x25)),
            (0x0100_0010, "Home", (0, 0x24)),
            (0x0100_0001, "Tab", (0, 0x09)),
            (0x0100_0008, "Pause", (0, 0x13)),
        ];
        for (key, text, combo) in cases {
            let mut saved = ShortcutsConfig::default();
            assign(&mut saved, &[("hideout".into(), key)], &shortcut_list::all(&[]), &swedish);
            assert_eq!(saved.keys("hideout", None), text);
            assert_eq!(hotkey::parse(text, &swedish), Some(combo), "{text}");
        }
    }

    #[test]
    fn keys_windows_has_no_hotkey_for_are_refused() {
        let c = check("hideout", CTRL | 0x3b, &ShortcutsConfig::default());
        assert_eq!(c.keys, "Ctrl+;");
        assert_eq!(c.refused, "Windows has no hotkey for Ctrl+;, so it can't be a shortcut.", "no ; key on the layout");
        assert_eq!(
            check("hideout", 0x0100_0048, &ShortcutsConfig::default()).refused,
            "Windows has no hotkey for F25, so it can't be a shortcut."
        );
        assert_eq!(check("hideout", 0, &ShortcutsConfig::default()).refused, "", "clearing is always fine");
    }

    #[test]
    fn keys_another_shortcut_has_are_a_conflict_and_save_moves_them() {
        let mut saved = ShortcutsConfig::default();
        saved.set("hideout", "alt+l".into());
        let c = check("exit", ALT | KEY_L, &saved);
        assert_eq!((c.keys.as_str(), c.conflict.as_str(), c.refused.as_str()), ("Alt+L", "Go to hideout", ""));
        // Price check keeps its default Ctrl+D until it's set.
        assert_eq!(check("exit", CTRL | KEY_D, &saved).conflict, "Price check hovered item");
        assert_eq!(check("price-check", CTRL | KEY_D, &saved).conflict, "", "its own keys aren't a conflict");

        assign(&mut saved, &[("exit".into(), ALT | KEY_L), ("currency".into(), CTRL | KEY_D)], &shortcut_list::all(&[]), &swedish);
        assert_eq!(saved.keys("exit", None), "Alt+L");
        assert_eq!(saved.keys("hideout", None), "", "taken");
        assert_eq!(saved.keys("currency", None), "Ctrl+D");
        assert_eq!(saved.keys("price-check", Some("CTRL+D")), "", "a default is taken too");
    }

    #[test]
    fn clearing_saves_no_keys_and_unknown_ids_are_left_out() {
        let mut saved = ShortcutsConfig::default();
        assign(&mut saved, &[("price-check".into(), 0), ("chat-9".into(), ALT | KEY_L)], &shortcut_list::all(&[]), &swedish);
        assert_eq!(saved.keys("price-check", Some("CTRL+D")), "");
        assert_eq!(saved.keys("chat-9", None), "", "no longer a shortcut");
    }
}

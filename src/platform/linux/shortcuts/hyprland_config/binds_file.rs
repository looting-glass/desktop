//! The file of binds Looting Glass writes for Hyprland, in the config language it runs, which
//! the user's own config sources.

use super::hypr_keys::HyprKeys;
use crate::config::ShortcutsConfig;
use crate::platform::linux::APP_ID;
use crate::platform::linux::hyprland::Syntax;
use crate::shortcut_list::Shortcut;

/// A shortcut on its keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Bind {
    pub id: String,
    pub keys: HyprKeys,
}

/// The binds of the `shortcuts` that have keys.
pub fn binds(shortcuts: &[Shortcut], keys: &ShortcutsConfig) -> Vec<Bind> {
    bound(shortcuts, keys).map(|(shortcut, keys)| Bind { id: shortcut.id.clone(), keys }).collect()
}

/// The whole file: a header saying where it comes from, then a line for each of `binds`.
pub fn contents(syntax: &dyn Syntax, shortcuts: &[Shortcut], keys: &ShortcutsConfig) -> String {
    let comment = syntax.comment();
    let header = [
        "Looting Glass's shortcuts. Looting Glass writes this file from its Settings → Shortcuts",
        "and replaces it when they change, so set the keys there instead of here.",
    ]
    .map(|line| format!("{comment} {line}"));
    let binds = bound(shortcuts, keys).map(|(shortcut, keys)| {
        let global = format!("{APP_ID}:{}", shortcut.id);
        super::super::commented(&syntax.bind(Some(&keys.trigger()), &global), comment, shortcut)
    });
    header.into_iter().chain(binds).map(|line| line + "\n").collect()
}

/// Whether the file needs writing, and Hyprland reloading: when `contents` differ from what's in
/// it, or it's missing (`on_disk` None).
pub fn changed(on_disk: Option<&str>, contents: &str) -> bool {
    on_disk != Some(contents)
}

/// The `shortcuts` that have keys Hyprland can bind, with those keys. Keys mistyped in the
/// config by hand are left out, and logged.
fn bound<'a>(shortcuts: &'a [Shortcut], keys: &ShortcutsConfig) -> impl Iterator<Item = (&'a Shortcut, HyprKeys)> {
    shortcuts.iter().filter_map(|shortcut| {
        let text = keys.keys(&shortcut.id, shortcut.default_keys);
        if text.is_empty() {
            return None;
        }
        let keys = HyprKeys::parse(&text);
        if keys.is_none() {
            log::warn!("[hyprland.keys] {} = {text:?}: Hyprland has no such key", shortcut.id);
        }
        Some((shortcut, keys?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::linux::hyprland::{Hyprlang, Lua};
    use crate::shortcut_list;

    fn keys(set: &[(&str, &str)]) -> ShortcutsConfig {
        let mut keys = ShortcutsConfig::default();
        for (id, k) in set {
            keys.set(id, k.to_string());
        }
        keys
    }

    #[test]
    fn shortcuts_with_keys_are_bound_and_the_rest_left_out() {
        let list = shortcut_list::all(&[]);
        let binds = binds(&list, &keys(&[("currency", ""), ("hideout", "F5"), ("exit", "Ctrl+Bogus")]));
        let ids: Vec<(&str, String)> = binds.iter().map(|b| (b.id.as_str(), b.keys.trigger())).collect();
        assert_eq!(ids, [("price-check", "CTRL+D".to_string()), ("hideout", "F5".to_string())], "default, cleared, set, unreadable");
    }

    #[test]
    fn only_a_changed_or_missing_file_is_written() {
        assert!(!changed(Some("bind = CTRL, D, …\n"), "bind = CTRL, D, …\n"), "the keys didn't change");
        assert!(changed(Some("bind = CTRL, D, …\n"), "bind = CTRL, F, …\n"));
        assert!(changed(None, "bind = CTRL, D, …\n"), "deleted by hand");
    }

    #[test]
    fn hyprland_conf_gets_bind_lines() {
        let text = contents(&Hyprlang, &shortcut_list::all(&[]), &keys(&[("hideout", "Ctrl+,")]));
        assert_eq!(
            text,
            "\
# Looting Glass's shortcuts. Looting Glass writes this file from its Settings → Shortcuts
# and replaces it when they change, so set the keys there instead of here.
bind = CTRL, D, global, dev.lootingglass.LootingGlass:price-check   # Price check hovered item
bind = CTRL SHIFT, D, global, dev.lootingglass.LootingGlass:currency   # Currency prices
bind = CTRL, comma, global, dev.lootingglass.LootingGlass:hideout   # Go to hideout
"
        );
    }

    #[test]
    fn hyprland_lua_gets_bind_calls() {
        let text = contents(&Lua, &shortcut_list::all(&[]), &keys(&[("currency", "")]));
        assert_eq!(
            text,
            "\
-- Looting Glass's shortcuts. Looting Glass writes this file from its Settings → Shortcuts
-- and replaces it when they change, so set the keys there instead of here.
hl.bind(\"CTRL + D\", hl.dsp.global(\"dev.lootingglass.LootingGlass:price-check\"))   -- Price check hovered item
"
        );
    }
}

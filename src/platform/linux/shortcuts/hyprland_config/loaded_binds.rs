//! The binds Hyprland has loaded for our shortcuts, from `hyprctl binds -j`: whether the ones
//! our file sets are among them (so its `source` line is in place), and which shortcuts are also
//! bound somewhere else, such as by hand in the user's own config.

use super::binds_file::Bind;
use super::hypr_keys::HyprKeys;
use crate::platform::linux::APP_ID;
use crate::shortcut_list::Shortcut;
use anyhow::{Context, Result};

/// One entry of `hyprctl binds -j`, with the fields we look at.
#[derive(serde::Deserialize)]
struct Entry {
    modmask: u32,
    key: String,
    dispatcher: String,
    arg: String,
}

/// Hyprland's binds of our shortcuts.
#[derive(Debug, PartialEq)]
pub struct LoadedBinds(Vec<Bind>);

impl LoadedBinds {
    /// Our shortcuts' binds in the reply of `hyprctl binds -j`.
    pub fn parse(json: &str) -> Result<LoadedBinds> {
        let entries: Vec<Entry> = serde_json::from_str(json).context("reading hyprctl binds -j")?;
        let prefix = format!("{APP_ID}:");
        Ok(LoadedBinds(
            entries
                .into_iter()
                .filter(|e| e.dispatcher == "global")
                .filter_map(|e| {
                    let id = e.arg.strip_prefix(&prefix)?;
                    Some(Bind { id: id.into(), keys: HyprKeys { modmask: e.modmask, key: e.key } })
                })
                .collect(),
        ))
    }

    /// Every bind in `ours` is loaded, so Hyprland sources our file. False when `ours` is empty:
    /// a file without binds can't tell.
    pub fn loads_all(&self, ours: &[Bind]) -> bool {
        !ours.is_empty() && ours.iter().all(|bind| self.0.iter().any(|loaded| same(loaded, bind)))
    }

    /// The ids of shortcuts bound beyond `ours`, in the order Hyprland lists them: each loaded
    /// bind that isn't one of ours, such as a hand-written line from before Settings could set
    /// the keys, which would make the key fire twice.
    pub fn bound_elsewhere(&self, ours: &[Bind]) -> Vec<String> {
        let mut unmatched: Vec<&Bind> = ours.iter().collect();
        let mut elsewhere: Vec<String> = Vec::new();
        for loaded in &self.0 {
            match unmatched.iter().position(|bind| same(loaded, bind)) {
                Some(i) => {
                    unmatched.remove(i);
                }
                None if !elsewhere.contains(&loaded.id) => elsewhere.push(loaded.id.clone()),
                None => {}
            }
        }
        elsewhere
    }
}

/// What Settings says about the shortcuts in `ids` bound elsewhere, naming them as `shortcuts`
/// describes them; empty for none.
pub fn bound_elsewhere_warning(ids: &[String], shortcuts: &[Shortcut]) -> String {
    let names: Vec<&str> = shortcuts.iter().filter(|s| ids.contains(&s.id)).map(|s| s.description.as_str()).collect();
    let (those, their, them) = match names.as_slice() {
        [] => return String::new(),
        [_] => ("that bind", "its", "it"),
        _ => ("those binds", "their", "them"),
    };
    format!(
        "Your Hyprland config also binds {}. Remove {those} from your own config, or {their} keys may do {them} twice.",
        listed(&names)
    )
}

/// "A", "A and B", "A, B and C".
fn listed(names: &[&str]) -> String {
    match names {
        [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.join(""),
    }
}

/// The same shortcut on the same keys. Hyprland reports the key as the config spells it, and
/// xkb names don't depend on case ("d" is "D").
fn same(a: &Bind, b: &Bind) -> bool {
    a.id == b.id && a.keys.modmask == b.keys.modmask && a.keys.key.eq_ignore_ascii_case(&b.keys.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(modmask: u32, key: &str, dispatcher: &str, arg: &str) -> String {
        format!(
            r#"{{"locked":false,"mouse":false,"release":false,"repeat":false,"longPress":false,"non_consuming":false,"has_description":false,"modmask":{modmask},"submap":"","key":"{key}","keycode":0,"catch_all":false,"description":"","dispatcher":"{dispatcher}","arg":"{arg}"}}"#
        )
    }

    fn reply(entries: &[String]) -> LoadedBinds {
        LoadedBinds::parse(&format!("[{}]", entries.join(","))).unwrap()
    }

    fn ours(id: &str, modmask: u32, key: &str) -> Bind {
        Bind { id: id.into(), keys: HyprKeys { modmask, key: key.into() } }
    }

    fn global(id: &str) -> String {
        format!("dev.lootingglass.LootingGlass:{id}")
    }

    #[test]
    fn only_our_global_shortcuts_count() {
        let loaded = reply(&[
            entry(64, "Q", "killactive", ""),
            entry(4, "D", "global", &global("price-check")),
            entry(4, "X", "global", "org.other.App:price-check"),
        ]);
        assert_eq!(loaded, LoadedBinds(vec![ours("price-check", 4, "D")]));
    }

    #[test]
    fn our_file_is_sourced_when_all_its_binds_are_loaded() {
        let file = [ours("price-check", 4, "D"), ours("currency", 5, "D")];
        let loaded = reply(&[entry(4, "d", "global", &global("price-check")), entry(5, "D", "global", &global("currency"))]);
        assert!(loaded.loads_all(&file));
        assert!(!reply(&[entry(4, "D", "global", &global("price-check"))]).loads_all(&file), "currency is missing");
        assert!(!reply(&[]).loads_all(&file));
        assert!(!loaded.loads_all(&[]), "nothing to tell from");
    }

    #[test]
    fn a_key_changed_in_settings_but_not_reloaded_is_not_loaded() {
        let loaded = reply(&[entry(4, "D", "global", &global("price-check"))]);
        assert!(!loaded.loads_all(&[ours("price-check", 4, "F")]));
    }

    #[test]
    fn binds_beyond_our_file_are_named_once() {
        let file = [ours("price-check", 4, "D")];
        let loaded = reply(&[
            entry(4, "D", "global", &global("price-check")),
            entry(4, "D", "global", &global("price-check")),
            entry(0, "F1", "global", &global("hideout")),
            entry(0, "F2", "global", &global("hideout")),
        ]);
        assert_eq!(loaded.bound_elsewhere(&file), ["price-check", "hideout"]);
    }

    #[test]
    fn our_own_binds_alone_are_not_bound_elsewhere() {
        let file = [ours("price-check", 4, "D"), ours("currency", 5, "D")];
        let loaded = reply(&[entry(4, "D", "global", &global("price-check")), entry(5, "D", "global", &global("currency"))]);
        assert!(loaded.bound_elsewhere(&file).is_empty());
    }

    #[test]
    fn before_our_file_every_bind_is_elsewhere() {
        let loaded = reply(&[entry(4, "D", "global", &global("price-check"))]);
        assert_eq!(loaded.bound_elsewhere(&[]), ["price-check"]);
    }

    #[test]
    fn the_warning_names_the_shortcuts_in_settings_order() {
        let list = crate::shortcut_list::all(&[]);
        let warn = |ids: &[&str]| bound_elsewhere_warning(&ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(), &list);
        assert_eq!(warn(&[]), "");
        assert_eq!(
            warn(&["price-check"]),
            "Your Hyprland config also binds Price check hovered item. Remove that bind from your own config, or its keys may do it twice."
        );
        assert_eq!(
            warn(&["hideout", "price-check", "currency"]),
            "Your Hyprland config also binds Price check hovered item, Currency prices and Go to hideout. Remove those binds from your own config, or their keys may do them twice."
        );
    }

    #[test]
    fn an_unreadable_reply_is_an_error() {
        assert!(LoadedBinds::parse("unknown request").is_err());
        assert!(LoadedBinds::parse("[]").is_ok());
    }
}

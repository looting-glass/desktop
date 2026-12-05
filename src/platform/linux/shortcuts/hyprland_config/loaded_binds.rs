//! The binds Hyprland has loaded for our shortcuts, from `hyprctl binds -j`: whether the ones
//! our file sets are among them (so its `source` line is in place), and which shortcuts are also
//! bound somewhere else, such as by hand in the user's own config. The reply doesn't say which
//! file a bind came from, so ours are told apart by their description (`binds_file::description`).

use super::binds_file::{self, Bind};
use super::hypr_keys::HyprKeys;
use crate::platform::linux::APP_ID;
use crate::shortcut_list::Shortcut;
use anyhow::{Context, Result};

/// One entry of `hyprctl binds -j`, with the fields we look at.
#[derive(serde::Deserialize)]
struct Entry {
    modmask: u32,
    key: String,
    #[serde(default)]
    description: String,
    dispatcher: String,
    arg: String,
}

/// A loaded bind of one of our shortcuts.
#[derive(Debug, PartialEq)]
struct Loaded {
    bind: Bind,
    /// It has our description, so it comes from our file.
    ours: bool,
}

/// Hyprland's binds of our shortcuts.
#[derive(Debug, PartialEq)]
pub struct LoadedBinds(Vec<Loaded>);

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
                    Some(Loaded {
                        ours: e.description == binds_file::description(id),
                        bind: Bind { id: id.into(), keys: HyprKeys { modmask: e.modmask, key: e.key } },
                    })
                })
                .collect(),
        ))
    }

    /// Every bind of our file (`ours`) is loaded from it, so the user's config sources it. True
    /// when the file binds nothing: there's nothing to load, so nothing to ask the user for.
    pub fn loads_all(&self, ours: &[Bind]) -> bool {
        ours.iter().all(|bind| self.0.iter().any(|loaded| loaded.ours && same_keys(&loaded.bind, bind)))
    }

    /// The ids of shortcuts bound outside our file, once each in the order Hyprland lists them,
    /// such as by a hand-written line from before Settings could set the keys.
    pub fn bound_elsewhere(&self) -> Vec<String> {
        let mut elsewhere: Vec<String> = Vec::new();
        for loaded in self.0.iter().filter(|loaded| !loaded.ours) {
            if !elsewhere.contains(&loaded.bind.id) {
                elsewhere.push(loaded.bind.id.clone());
            }
        }
        elsewhere
    }
}

/// What Settings says about the shortcuts in `ids` bound elsewhere, naming them as `shortcuts`
/// describes them; empty for none. Before the file is set up as well as after, a key bound both
/// there and in the user's config would do the action twice.
pub fn bound_elsewhere_warning(ids: &[String], shortcuts: &[Shortcut]) -> String {
    let names: Vec<&str> = shortcuts.iter().filter(|s| ids.contains(&s.id)).map(|s| s.description.as_str()).collect();
    let (those, their, them) = match names.as_slice() {
        [] => return String::new(),
        [_] => ("that bind", "its", "it"),
        _ => ("those binds", "their", "them"),
    };
    format!(
        "Your own Hyprland config binds {}. With Looting Glass's file loaded too, {their} keys may do {them} twice, so remove {those} from your config.",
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
fn same_keys(a: &Bind, b: &Bind) -> bool {
    a.id == b.id && a.keys.modmask == b.keys.modmask && a.keys.key.eq_ignore_ascii_case(&b.keys.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bind of shortcut `id` as `hyprctl binds -j` lists it, from our file when `ours`.
    fn entry(modmask: u32, key: &str, id: &str, ours: bool) -> String {
        let description = if ours { binds_file::description(id) } else { String::new() };
        raw(modmask, key, "global", &format!("dev.lootingglass.LootingGlass:{id}"), &description)
    }

    fn raw(modmask: u32, key: &str, dispatcher: &str, arg: &str, description: &str) -> String {
        let has_description = !description.is_empty();
        format!(
            r#"{{"locked":false,"mouse":false,"release":false,"repeat":false,"longPress":false,"non_consuming":false,"has_description":{has_description},"modmask":{modmask},"submap":"","key":"{key}","keycode":0,"catch_all":false,"description":"{description}","dispatcher":"{dispatcher}","arg":"{arg}"}}"#
        )
    }

    fn reply(entries: &[String]) -> LoadedBinds {
        LoadedBinds::parse(&format!("[{}]", entries.join(","))).unwrap()
    }

    fn file_bind(id: &str, modmask: u32, key: &str) -> Bind {
        Bind { id: id.into(), keys: HyprKeys { modmask, key: key.into() } }
    }

    #[test]
    fn only_our_global_shortcuts_count() {
        let loaded = reply(&[
            raw(64, "Q", "killactive", "", ""),
            entry(4, "D", "price-check", true),
            raw(4, "X", "global", "org.other.App:price-check", ""),
        ]);
        assert_eq!(loaded, LoadedBinds(vec![Loaded { bind: file_bind("price-check", 4, "D"), ours: true }]));
    }

    #[test]
    fn our_file_is_sourced_when_all_its_binds_are_loaded_from_it() {
        let file = [file_bind("price-check", 4, "D"), file_bind("currency", 5, "D")];
        assert!(reply(&[entry(4, "d", "price-check", true), entry(5, "D", "currency", true)]).loads_all(&file));
        assert!(!reply(&[entry(4, "D", "price-check", true)]).loads_all(&file), "currency is missing");
        assert!(!reply(&[]).loads_all(&file));
    }

    #[test]
    fn a_hand_written_bind_on_the_same_keys_is_not_our_file() {
        let file = [file_bind("price-check", 4, "D")];
        let loaded = reply(&[entry(4, "D", "price-check", false)]);
        assert!(!loaded.loads_all(&file), "so Settings still shows the source line");
        assert_eq!(loaded.bound_elsewhere(), ["price-check"]);
    }

    #[test]
    fn a_key_changed_in_settings_but_not_reloaded_is_not_loaded() {
        assert!(!reply(&[entry(4, "D", "price-check", true)]).loads_all(&[file_bind("price-check", 4, "F")]));
    }

    #[test]
    fn a_file_without_binds_needs_nothing_loaded() {
        assert!(reply(&[]).loads_all(&[]));
    }

    #[test]
    fn binds_outside_our_file_are_named_once() {
        let loaded = reply(&[
            entry(4, "D", "price-check", true),
            entry(4, "D", "price-check", false),
            entry(0, "F1", "hideout", false),
            entry(0, "F2", "hideout", false),
        ]);
        assert_eq!(loaded.bound_elsewhere(), ["price-check", "hideout"]);
    }

    #[test]
    fn our_own_binds_alone_are_not_bound_elsewhere() {
        let loaded = reply(&[entry(4, "D", "price-check", true), entry(4, "F", "price-check", true)]);
        assert!(loaded.bound_elsewhere().is_empty(), "even an old key of ours, before a reload");
    }

    #[test]
    fn the_warning_names_the_shortcuts_in_settings_order() {
        let list = crate::shortcut_list::all(&[]);
        let warn = |ids: &[&str]| bound_elsewhere_warning(&ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(), &list);
        assert_eq!(warn(&[]), "");
        assert_eq!(
            warn(&["price-check"]),
            "Your own Hyprland config binds Price check hovered item. With Looting Glass's file loaded too, its keys may do it twice, so remove that bind from your config."
        );
        assert_eq!(
            warn(&["hideout", "price-check", "currency"]),
            "Your own Hyprland config binds Price check hovered item, Currency prices and Go to hideout. With Looting Glass's file loaded too, their keys may do them twice, so remove those binds from your config."
        );
    }

    #[test]
    fn an_unreadable_reply_is_an_error() {
        assert!(LoadedBinds::parse("unknown request").is_err());
        assert!(LoadedBinds::parse("[]").is_ok());
    }
}

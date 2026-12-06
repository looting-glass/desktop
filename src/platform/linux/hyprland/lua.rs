//! Lua, the language of `hyprland.lua` (Hyprland from 0.55, and the only one from 0.57).

use super::{GameAction, Syntax, game_window};
use std::path::Path;

pub struct Lua;

impl Syntax for Lua {
    fn file_name(&self) -> &'static str {
        "hyprland.lua"
    }

    fn comment(&self) -> &'static str {
        "--"
    }

    /// One dispatcher call: `hyprctl dispatch` runs it as `hl.dispatch(…)`. The window rule goes
    /// in a long string, which needs no escaping.
    fn dispatch(&self, action: GameAction) -> Vec<String> {
        let window = game_window();
        vec![match action {
            GameAction::SendCopy => format!(r#"hl.dsp.send_shortcut({{ mods = "CTRL", key = "C", window = [[{window}]] }})"#),
            GameAction::FocusGame => format!("hl.dsp.focus({{ window = [[{window}]] }})"),
        }]
    }

    /// Commented out without a key: a placeholder key would be a Lua error, which can stop the
    /// rest of hyprland.lua from loading.
    fn bind(&self, trigger: Option<&str>, global: &str) -> String {
        let bind = format!(r#"hl.bind("{}", hl.dsp.global("{global}"))"#, keys(trigger));
        if trigger.is_some() { bind } else { format!("-- {bind}") }
    }

    /// The description is one of the bind's flags, in the table after the dispatcher.
    fn described_bind(&self, trigger: &str, global: &str, description: &str) -> String {
        format!(r#"hl.bind("{}", hl.dsp.global("{global}"), {{ description = "{description}" }})"#, keys(Some(trigger)))
    }

    /// `require`, which Hyprland watches for changes, takes a module name relative to the config
    /// folder. Other files are run with `dofile`; the path goes in a long string, which needs no
    /// escaping.
    fn source(&self, file: &Path, config_dir: &Path) -> String {
        match module_name(file, config_dir) {
            Some(module) => format!(r#"require("{module}")"#),
            None => format!("dofile([[{}]])", file.display()),
        }
    }
}

/// "apps.lootingglass" for `<config_dir>/apps/lootingglass.lua`. None for a file elsewhere, or
/// with a dot in its folders or name, which would read as another folder.
fn module_name(file: &Path, config_dir: &Path) -> Option<String> {
    let relative = file.strip_prefix(config_dir).ok()?.to_str()?.strip_suffix(".lua")?;
    let parts: Vec<&str> = relative.split('/').collect();
    parts.iter().all(|part| !part.is_empty() && !part.contains('.')).then(|| parts.join("."))
}

/// "MODS + key" for a portal trigger: "CTRL+SHIFT+F7" is "CTRL + SHIFT + F7".
fn keys(trigger: Option<&str>) -> String {
    trigger.unwrap_or("KEY").replace('+', " + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_triggers_become_hyprland_lua_keys() {
        assert_eq!(keys(Some("CTRL+D")), "CTRL + D");
        assert_eq!(keys(Some("CTRL+SHIFT+F7")), "CTRL + SHIFT + F7");
        assert_eq!(keys(Some("F7")), "F7");
        assert_eq!(keys(None), "KEY");
    }

    #[test]
    fn dispatchers_are_one_lua_call() {
        assert_eq!(
            Lua.dispatch(GameAction::SendCopy),
            [r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "C", window = [[title:^Path of Exile( 2)?$]] })"#]
        );
        assert_eq!(Lua.dispatch(GameAction::FocusGame), ["hl.dsp.focus({ window = [[title:^Path of Exile( 2)?$]] })"]);
    }

    #[test]
    fn files_in_the_config_folder_are_required_as_modules() {
        let dir = Path::new("/home/me/.config/hypr");
        assert_eq!(Lua.source(&dir.join("lootingglass.lua"), dir), r#"require("lootingglass")"#);
        assert_eq!(Lua.source(&dir.join("apps/lootingglass.lua"), dir), r#"require("apps.lootingglass")"#);
    }

    #[test]
    fn other_files_are_run_by_their_path() {
        let dir = Path::new("/home/me/.config/hypr");
        assert_eq!(Lua.source(Path::new("/home/me/dots/lg.lua"), dir), "dofile([[/home/me/dots/lg.lua]])");
        assert_eq!(
            Lua.source(&dir.join("looting.glass.lua"), dir),
            "dofile([[/home/me/.config/hypr/looting.glass.lua]])",
            "a dot would read as a folder"
        );
    }

    #[test]
    fn described_binds_carry_their_description() {
        assert_eq!(
            Lua.described_bind("CTRL+D", "app:price-check", "Looting Glass: price-check"),
            r#"hl.bind("CTRL + D", hl.dsp.global("app:price-check"), { description = "Looting Glass: price-check" })"#
        );
    }

    #[test]
    fn binds_without_a_key_are_commented_out() {
        assert_eq!(Lua.bind(Some("CTRL+D"), "app:price-check"), r#"hl.bind("CTRL + D", hl.dsp.global("app:price-check"))"#);
        assert_eq!(Lua.bind(None, "app:settings"), r#"-- hl.bind("KEY", hl.dsp.global("app:settings"))"#);
    }
}

//! Lua, the language of `hyprland.lua` (Hyprland from 0.55, and the only one from 0.57).

use super::{GameAction, Syntax, game_window};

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
        assert_eq!(Lua.dispatch(GameAction::SendCopy), [
            r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "C", window = [[title:^Path of Exile( 2)?$]] })"#
        ]);
        assert_eq!(Lua.dispatch(GameAction::FocusGame), ["hl.dsp.focus({ window = [[title:^Path of Exile( 2)?$]] })"]);
    }

    #[test]
    fn binds_without_a_key_are_commented_out() {
        assert_eq!(Lua.bind(Some("CTRL+D"), "app:price-check"), r#"hl.bind("CTRL + D", hl.dsp.global("app:price-check"))"#);
        assert_eq!(Lua.bind(None, "app:settings"), r#"-- hl.bind("KEY", hl.dsp.global("app:settings"))"#);
    }
}

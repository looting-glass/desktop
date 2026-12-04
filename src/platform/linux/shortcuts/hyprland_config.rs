//! Hyprland: the portal registers our shortcuts, but Hyprland doesn't let apps choose their
//! keys, so the user binds them in its config, `hyprland.conf` or (from 0.55) `hyprland.lua`.

use super::ShortcutDef;
use crate::platform::BindHelp;
use crate::platform::linux::APP_ID;
use crate::platform::linux::hyprctl::ConfigLanguage;

/// A bind for each shortcut in the config language Hyprland runs, with its preferred key or a
/// placeholder to replace.
pub fn bind_help(language: ConfigLanguage) -> BindHelp {
    let line = match language {
        ConfigLanguage::Hyprlang => conf_line,
        ConfigLanguage::Lua => lua_line,
    };
    BindHelp {
        text: format!(
            "Hyprland binds global shortcuts in {}. Add a line for each one you want, with your own keys:",
            language.file_name()
        ),
        snippet: super::snippet(language.comment(), line),
        desktop_editor: false,
    }
}

fn conf_line(def: &ShortcutDef) -> String {
    format!("bind = {}, global, {APP_ID}:{}", conf_keys(def.preferred_trigger), def.id)
}

/// Commented out when there's no usual key: a placeholder key would be a Lua error, which can
/// stop the rest of hyprland.lua from loading.
fn lua_line(def: &ShortcutDef) -> String {
    let bind = format!(r#"hl.bind("{}", hl.dsp.global("{APP_ID}:{}"))"#, lua_keys(def.preferred_trigger), def.id);
    if def.preferred_trigger.is_some() { bind } else { format!("-- {bind}") }
}

/// hyprland.conf's "MODS, key" for a portal trigger: "CTRL+D" is "CTRL, D", "CTRL+SHIFT+F7" is
/// "CTRL SHIFT, F7". Without one, a placeholder key the user replaces.
fn conf_keys(trigger: Option<&str>) -> String {
    match trigger.map(|t| t.rsplit_once('+').unwrap_or(("", t))) {
        Some((mods, key)) => format!("{}, {key}", mods.replace('+', " ")),
        None => ", KEY".into(),
    }
}

/// hyprland.lua's "MODS + key" for a portal trigger: "CTRL+SHIFT+F7" is "CTRL + SHIFT + F7".
fn lua_keys(trigger: Option<&str>) -> String {
    trigger.unwrap_or("KEY").replace('+', " + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_triggers_become_hyprland_conf_keys() {
        assert_eq!(conf_keys(Some("CTRL+D")), "CTRL, D");
        assert_eq!(conf_keys(Some("CTRL+SHIFT+F7")), "CTRL SHIFT, F7");
        assert_eq!(conf_keys(Some("F7")), ", F7");
        assert_eq!(conf_keys(None), ", KEY");
    }

    #[test]
    fn portal_triggers_become_hyprland_lua_keys() {
        assert_eq!(lua_keys(Some("CTRL+D")), "CTRL + D");
        assert_eq!(lua_keys(Some("CTRL+SHIFT+F7")), "CTRL + SHIFT + F7");
        assert_eq!(lua_keys(Some("F7")), "F7");
        assert_eq!(lua_keys(None), "KEY");
    }

    #[test]
    fn price_check_gets_its_usual_key_in_either_language() {
        assert_eq!(
            bind_help(ConfigLanguage::Hyprlang).snippet.lines().next(),
            Some("bind = CTRL, D, global, dev.lootingglass.LootingGlass:price-check   # Price check hovered item")
        );
        assert_eq!(
            bind_help(ConfigLanguage::Lua).snippet.lines().next(),
            Some(r#"hl.bind("CTRL + D", hl.dsp.global("dev.lootingglass.LootingGlass:price-check"))   -- Price check hovered item"#)
        );
    }
}

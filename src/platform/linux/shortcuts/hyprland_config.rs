//! Hyprland: the portal registers our shortcuts, but Hyprland doesn't let apps choose their
//! keys, so the user binds them in its config, `hyprland.conf` or (from 0.55) `hyprland.lua`.

use crate::platform::BindHelp;
use crate::platform::linux::APP_ID;
use crate::platform::linux::hyprland::Syntax;

/// A bind for each shortcut in the config language Hyprland runs, with its preferred key or a
/// placeholder to replace.
pub fn bind_help(syntax: &dyn Syntax) -> BindHelp {
    BindHelp {
        text: format!(
            "Hyprland binds global shortcuts in {}. Add a line for each one you want, with your own keys:",
            syntax.file_name()
        ),
        snippet: super::snippet(syntax.comment(), |def| syntax.bind(def.preferred_trigger, &format!("{APP_ID}:{}", def.id))),
        desktop_editor: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::linux::hyprland::{Hyprlang, Lua};

    #[test]
    fn price_check_gets_its_usual_key_in_either_language() {
        assert_eq!(
            bind_help(&Hyprlang).snippet.lines().next(),
            Some("bind = CTRL, D, global, dev.lootingglass.LootingGlass:price-check   # Price check hovered item")
        );
        assert_eq!(
            bind_help(&Lua).snippet.lines().next(),
            Some(r#"hl.bind("CTRL + D", hl.dsp.global("dev.lootingglass.LootingGlass:price-check"))   -- Price check hovered item"#)
        );
    }
}

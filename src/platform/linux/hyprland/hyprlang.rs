//! hyprlang, the language of `hyprland.conf` (Hyprland up to 0.56).

use super::{GameAction, Syntax, game_window};
use std::path::Path;

pub struct Hyprlang;

impl Syntax for Hyprlang {
    fn file_name(&self) -> &'static str {
        "hyprland.conf"
    }

    fn comment(&self) -> &'static str {
        "#"
    }

    fn dispatch(&self, action: GameAction) -> Vec<String> {
        match action {
            GameAction::SendCopy => vec!["sendshortcut".into(), format!("CTRL, C, {}", game_window())],
            GameAction::FocusGame => vec!["focuswindow".into(), game_window()],
        }
    }

    fn bind(&self, trigger: Option<&str>, global: &str) -> String {
        format!("bind = {}, global, {global}", keys(trigger))
    }

    /// `bindd`: the description goes between the key and the dispatcher.
    fn described_bind(&self, trigger: &str, global: &str, description: &str) -> String {
        format!("bindd = {}, {description}, global, {global}", keys(Some(trigger)))
    }

    fn source(&self, file: &Path, _config_dir: &Path) -> String {
        format!("source = {}", file.display())
    }
}

/// "MODS, key" for a portal trigger: "CTRL+D" is "CTRL, D", "CTRL+SHIFT+F7" is "CTRL SHIFT, F7".
/// Without one, a placeholder key the user replaces.
fn keys(trigger: Option<&str>) -> String {
    match trigger.map(|t| t.rsplit_once('+').unwrap_or(("", t))) {
        Some((mods, key)) => format!("{}, {key}", mods.replace('+', " ")),
        None => ", KEY".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_triggers_become_hyprland_conf_keys() {
        assert_eq!(keys(Some("CTRL+D")), "CTRL, D");
        assert_eq!(keys(Some("CTRL+SHIFT+F7")), "CTRL SHIFT, F7");
        assert_eq!(keys(Some("F7")), ", F7");
        assert_eq!(keys(None), ", KEY");
    }

    #[test]
    fn dispatchers_take_the_name_and_its_arguments() {
        assert_eq!(Hyprlang.dispatch(GameAction::SendCopy), ["sendshortcut", "CTRL, C, title:^Path of Exile( 2)?$"]);
        assert_eq!(Hyprlang.dispatch(GameAction::FocusGame), ["focuswindow", "title:^Path of Exile( 2)?$"]);
    }

    #[test]
    fn described_binds_carry_their_description() {
        assert_eq!(
            Hyprlang.described_bind("CTRL+D", "app:price-check", "Looting Glass: price-check"),
            "bindd = CTRL, D, Looting Glass: price-check, global, app:price-check"
        );
    }

    #[test]
    fn files_are_sourced_by_their_path() {
        let source = Hyprlang.source(Path::new("/home/me/.config/hypr/lootingglass.conf"), Path::new("/home/me/.config/hypr"));
        assert_eq!(source, "source = /home/me/.config/hypr/lootingglass.conf");
    }

    #[test]
    fn binds_name_the_portal_shortcut() {
        assert_eq!(Hyprlang.bind(Some("CTRL+D"), "app:price-check"), "bind = CTRL, D, global, app:price-check");
    }
}

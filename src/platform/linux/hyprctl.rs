//! Hyprland's `hyprctl` dispatchers, which the `Hyprctl` key sender and focus providers use.
//! EXPERIMENTAL, not yet tested on a real Hyprland session.
//!
//! `hyprctl dispatch` takes the syntax of the config language Hyprland runs: hyprlang
//! (`hyprland.conf`, up to 0.56) or Lua (`hyprland.lua`, from 0.55, and the only one from 0.57),
//! where it's shorthand for `hl.dispatch(…)`. The language is asked for once and kept, so switching
//! config languages with `hyprctl reload full-reset` needs a restart of Looting Glass.

use super::{GAME_TITLE, cli};
use anyhow::{Result, bail};
use tokio::sync::OnceCell;

/// The config language of the running Hyprland, which sets the syntax of dispatchers and binds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigLanguage {
    Hyprlang,
    Lua,
}

impl ConfigLanguage {
    /// The config file the user binds keys in.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Hyprlang => "hyprland.conf",
            Self::Lua => "hyprland.lua",
        }
    }

    /// What starts a comment in that file.
    pub fn comment(self) -> &'static str {
        match self {
            Self::Hyprlang => "#",
            Self::Lua => "--",
        }
    }

    /// From what `hyprctl eval return` said: "ok" from a Lua config. Hyprlang configs refuse it
    /// ("eval is only supported with the lua config manager").
    fn from_eval(reply: &str) -> Self {
        if reply.trim() == "ok" { Self::Lua } else { Self::Hyprlang }
    }
}

/// The running Hyprland's config language, asked for on first use. Only an answer is kept: if
/// hyprctl couldn't be run, or (before 0.55) doesn't know `eval`, the next call asks again.
pub async fn config_language() -> ConfigLanguage {
    static LANGUAGE: OnceCell<ConfigLanguage> = OnceCell::const_new();
    let asked = LANGUAGE
        .get_or_try_init(|| async {
            let language = ConfigLanguage::from_eval(&cli::run("hyprctl", &["eval", "return"]).await?);
            log::info!("Hyprland config language: {language:?}");
            anyhow::Ok(language)
        })
        .await;
    asked.copied().unwrap_or_else(|e| {
        log::debug!("hyprctl eval: {e:#}");
        ConfigLanguage::Hyprlang
    })
}

/// What we ask Hyprland to do to the game window, each through one of its dispatchers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    /// Send Ctrl+C to the game, which copies the hovered item.
    SendCopy,
    /// Give the game the focus back.
    FocusGame,
}

impl GameAction {
    /// What follows `hyprctl dispatch` for this action in `language`.
    fn args(self, language: ConfigLanguage) -> Vec<String> {
        // A window rule, which both languages take. In a Lua long string it needs no escaping.
        let window = format!("title:{GAME_TITLE}");
        match (language, self) {
            (ConfigLanguage::Hyprlang, Self::SendCopy) => vec!["sendshortcut".into(), format!("CTRL, C, {window}")],
            (ConfigLanguage::Hyprlang, Self::FocusGame) => vec!["focuswindow".into(), window],
            (ConfigLanguage::Lua, Self::SendCopy) => {
                vec![format!(r#"hl.dsp.send_shortcut({{ mods = "CTRL", key = "C", window = [[{window}]] }})"#)]
            }
            (ConfigLanguage::Lua, Self::FocusGame) => vec![format!("hl.dsp.focus({{ window = [[{window}]] }})")],
        }
    }
}

pub async fn dispatch(action: GameAction) -> Result<()> {
    let args = action.args(config_language().await);
    let mut command = vec!["dispatch"];
    command.extend(args.iter().map(String::as_str));
    // hyprctl exits successfully even when the dispatcher fails, and says so instead of "ok".
    let reply = cli::run("hyprctl", &command).await?;
    if reply.trim() != "ok" {
        bail!("hyprctl dispatch {} failed: {}", args.join(" "), reply.trim());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lua_config_evaluates_lua() {
        assert_eq!(ConfigLanguage::from_eval("ok\n"), ConfigLanguage::Lua);
        assert_eq!(ConfigLanguage::from_eval("eval is only supported with the lua config manager"), ConfigLanguage::Hyprlang);
    }

    #[test]
    fn hyprlang_takes_the_dispatcher_and_its_arguments() {
        assert_eq!(GameAction::SendCopy.args(ConfigLanguage::Hyprlang), [
            "sendshortcut",
            "CTRL, C, title:^Path of Exile( 2)?$"
        ]);
        assert_eq!(GameAction::FocusGame.args(ConfigLanguage::Hyprlang), ["focuswindow", "title:^Path of Exile( 2)?$"]);
    }

    #[test]
    fn lua_takes_one_dispatcher_call() {
        assert_eq!(GameAction::SendCopy.args(ConfigLanguage::Lua), [
            r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "C", window = [[title:^Path of Exile( 2)?$]] })"#
        ]);
        assert_eq!(GameAction::FocusGame.args(ConfigLanguage::Lua), [
            "hl.dsp.focus({ window = [[title:^Path of Exile( 2)?$]] })"
        ]);
    }
}

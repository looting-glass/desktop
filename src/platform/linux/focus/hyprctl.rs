//! Focus the game through Hyprland's focus dispatcher, then read back the window it focused.

use crate::platform::GameWindow;
use crate::platform::linux::hyprland::{GameAction, dispatch};
use crate::platform::linux::{cli, is_game_title};
use anyhow::{Context, Result};
use serde::Deserialize;

pub async fn focus_game() -> Option<GameWindow> {
    if let Err(e) = dispatch(GameAction::FocusGame).await {
        log::warn!("could not refocus the game via Hyprland: {e:#}");
        return None;
    }
    let reply = cli::run("hyprctl", &["activewindow", "-j"]).await;
    reply.and_then(|json| game_window(&json)).inspect_err(|e| log::warn!("hyprctl activewindow: {e:#}")).ok().flatten()
}

/// `hyprctl activewindow -j`, of which we read two fields.
#[derive(Deserialize)]
struct ActiveWindow {
    #[serde(default)]
    class: String,
    #[serde(default)]
    title: String,
}

/// The focused window from `hyprctl activewindow -j`, if it's the game.
fn game_window(json: &str) -> Result<Option<GameWindow>> {
    let active: ActiveWindow = serde_json::from_str(json).with_context(|| format!("unexpected reply {json:?}"))?;
    Ok(is_game_title(&active.title).then_some(GameWindow { class: active.class, title: active.title }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_focused_game() {
        let json = r#"{ "address": "0x5f0e", "class": "steam_app_2694490", "title": "Path of Exile 2",
                        "initialClass": "steam_app_2694490", "pid": 4242 }"#;
        let window = GameWindow { class: "steam_app_2694490".into(), title: "Path of Exile 2".into() };
        assert_eq!(game_window(json).unwrap(), Some(window));
    }

    #[test]
    fn another_focused_window_isnt_the_game() {
        assert_eq!(game_window(r#"{ "class": "firefox", "title": "Path of Exile Wiki" }"#).unwrap(), None);
        // Nothing focused.
        assert_eq!(game_window("{}").unwrap(), None);
    }

    #[test]
    fn malformed_reply() {
        assert!(game_window("Invalid").is_err());
    }
}

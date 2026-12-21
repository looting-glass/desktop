//! Focus the game through Hyprland's focus dispatcher, then read back the window it focused. A
//! game that has the focus already is left alone, since the dispatcher warps the cursor.

use crate::platform::GameWindow;
use crate::platform::linux::hyprland::{GameAction, dispatch};
use crate::platform::linux::{cli, is_game_title};
use anyhow::{Context, Result};
use serde::Deserialize;

pub async fn focus_game() -> Option<GameWindow> {
    focus_game_with(active_game, || dispatch(GameAction::FocusGame)).await
}

/// Focus the game with `focus` only when `active` says it doesn't have the focus already:
/// Hyprland's focus dispatcher warps the cursor to the window's centre (unless `cursor:no_warps`
/// is set), which would pull it off the item the player hovers.
async fn focus_game_with<Active, Focused>(active: impl Fn() -> Active, focus: impl FnOnce() -> Focused) -> Option<GameWindow>
where
    Active: Future<Output = Option<GameWindow>>,
    Focused: Future<Output = Result<()>>,
{
    if let Some(game) = active().await {
        return Some(game);
    }

    if let Err(e) = focus().await {
        log::warn!("could not refocus the game via Hyprland: {e:#}");
        return None;
    }

    active().await
}

/// The focused window, if it's the game.
async fn active_game() -> Option<GameWindow> {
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

    fn run<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
    }

    fn game() -> GameWindow {
        GameWindow { class: "steam_app_238960".into(), title: "Path of Exile".into() }
    }

    #[test]
    fn focused_game_isnt_focused_again() {
        let focused = run(focus_game_with(|| async { Some(game()) }, || async { panic!("focus dispatcher sent") }));
        assert_eq!(focused, Some(game()));
    }

    #[test]
    fn game_in_the_background_is_focused() {
        let dispatched = std::cell::Cell::new(false);
        let active = || async { dispatched.get().then(game) };
        let focused = run(focus_game_with(active, || async {
            dispatched.set(true);
            Ok(())
        }));
        assert_eq!(focused, Some(game()));
    }

    #[test]
    fn focus_that_leaves_another_window_in_front_finds_no_game() {
        let focused = run(focus_game_with(|| async { None }, || async { Ok(()) }));
        assert_eq!(focused, None);
    }

    #[test]
    fn failed_focus_finds_no_game() {
        let focused = run(focus_game_with(|| async { None }, || async { anyhow::bail!("window not found") }));
        assert_eq!(focused, None);
    }
}

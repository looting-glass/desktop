//! Focus the game through Umbriel's IPC: find its window with `umbriel windows --json`, then
//! `umbriel msg window-focus <id>`. EXPERIMENTAL, not yet tested on a real Umbriel session.

use crate::platform::GameWindow;
use crate::platform::linux::{cli, is_game_title};
use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub async fn focus_game() -> Option<GameWindow> {
    run().await.inspect_err(|e| log::warn!("could not refocus the game via Umbriel: {e:#}")).ok()
}

async fn run() -> Result<GameWindow> {
    let listing = cli::run("umbriel", &["windows", "--json"]).await?;
    let Some((id, window)) = game_window(&listing)? else {
        bail!("the game window isn't open");
    };
    cli::run("umbriel", &["msg", "window-focus", &id]).await?;
    Ok(window)
}

/// `umbriel windows --json`. Umbriel's docs name the fields but don't show the whole reply, which
/// is either the list itself or, as on its socket, wrapped in `{"ok": …}`.
#[derive(Deserialize)]
#[serde(untagged)]
enum Listing {
    Windows(Vec<Window>),
    Reply { ok: Vec<Window> },
}

#[derive(Deserialize)]
struct Window {
    id: serde_json::Value,
    #[serde(default)]
    app_id: String,
    #[serde(default)]
    title: String,
}

/// The game's window in Umbriel's window listing, with its id, if it's open.
fn game_window(listing: &str) -> Result<Option<(String, GameWindow)>> {
    let (Listing::Windows(windows) | Listing::Reply { ok: windows }) =
        serde_json::from_str(listing).with_context(|| format!("unexpected window listing {listing:?}"))?;
    Ok(windows.into_iter().find(|w| is_game_title(&w.title)).map(|w| {
        let id = match w.id {
            serde_json::Value::String(id) => id,
            id => id.to_string(),
        };
        (id, GameWindow { class: w.app_id, title: w.title })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = r#"[
        { "id": "7", "app_id": "firefox", "title": "Trade - Path of Exile — Mozilla Firefox", "focused": false },
        { "id": "12", "app_id": "steam_app_2694490", "title": "Path of Exile 2", "focused": true }
    ]"#;

    #[test]
    fn finds_the_game_not_the_trade_site() {
        let (id, window) = game_window(LISTING).unwrap().unwrap();
        assert_eq!(id, "12");
        assert_eq!(window, GameWindow { class: "steam_app_2694490".into(), title: "Path of Exile 2".into() });
    }

    #[test]
    fn reads_the_socket_form_and_numeric_ids() {
        let listing = r#"{ "ok": [ { "id": 3, "title": "Path of Exile" } ] }"#;
        let (id, window) = game_window(listing).unwrap().unwrap();
        assert_eq!((id.as_str(), window.class.as_str()), ("3", ""));
    }

    #[test]
    fn no_game_window() {
        assert_eq!(game_window("[]").unwrap(), None);
        assert_eq!(game_window(r#"[ { "id": "1", "title": "Path of Exile Wiki" } ]"#).unwrap(), None);
    }

    #[test]
    fn malformed_listing() {
        for listing in ["", "not json", r#"{ "err": "no such command" }"#] {
            assert!(game_window(listing).is_err(), "{listing:?}");
        }
    }
}

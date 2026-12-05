//! Focus the game through Sway's IPC, with a `swaymsg` command, after finding its window in
//! `swaymsg -t get_tree`. EXPERIMENTAL, not yet tested on a real Sway session.

use crate::platform::GameWindow;
use crate::platform::linux::{cli, is_game_title};
use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub async fn focus_game() -> Option<GameWindow> {
    run().await.inspect_err(|e| log::warn!("could not refocus the game via Sway: {e:#}")).ok()
}

async fn run() -> Result<GameWindow> {
    let Some((id, window)) = game_window(&cli::run("swaymsg", &["-t", "get_tree"]).await?)? else {
        bail!("the game window isn't open");
    };
    // swaymsg exits with an error when the command fails.
    cli::run("swaymsg", &[&format!("[con_id={id}] focus")]).await?;
    Ok(window)
}

/// A node of Sway's tree: an output, workspace, container or window.
#[derive(Deserialize)]
struct Node {
    /// The container id, which `[con_id=…]` picks it by.
    id: u64,
    name: Option<String>,
    /// Wayland windows.
    app_id: Option<String>,
    /// XWayland windows, which the game is under Wine.
    window_properties: Option<WindowProperties>,
    #[serde(default)]
    nodes: Vec<Node>,
    #[serde(default)]
    floating_nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct WindowProperties {
    class: Option<String>,
}

impl Node {
    fn find_game(self) -> Option<(u64, GameWindow)> {
        if let Some(title) = self.name.filter(|name| is_game_title(name)) {
            let class = self.app_id.or(self.window_properties.and_then(|p| p.class)).unwrap_or_default();
            return Some((self.id, GameWindow { class, title }));
        }
        self.nodes.into_iter().chain(self.floating_nodes).find_map(Node::find_game)
    }
}

/// The game's window in the tree `swaymsg -t get_tree` prints, with its container id, if it's open.
fn game_window(tree: &str) -> Result<Option<(u64, GameWindow)>> {
    let root: Node = serde_json::from_str(tree).with_context(|| format!("unexpected Sway tree {tree:?}"))?;
    Ok(root.find_game())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = r#"{ "id": 1, "name": "root", "nodes": [
        { "id": 3, "name": "DP-1", "nodes": [
            { "id": 4, "name": "1", "nodes": [
                { "id": 7, "name": "Trade - Path of Exile — Mozilla Firefox", "app_id": "firefox", "nodes": [] }
            ], "floating_nodes": [
                { "id": 8, "name": null, "nodes": [
                    { "id": 9, "name": "Path of Exile", "app_id": null,
                      "window_properties": { "class": "steam_app_238960", "title": "Path of Exile" }, "nodes": [] }
                ] }
            ] }
        ] }
    ] }"#;

    #[test]
    fn finds_the_game_under_xwayland_not_the_trade_site() {
        let window = GameWindow { class: "steam_app_238960".into(), title: "Path of Exile".into() };
        assert_eq!(game_window(TREE).unwrap(), Some((9, window)));
    }

    #[test]
    fn a_wayland_game_window_has_an_app_id() {
        let tree = r#"{ "id": 1, "name": "root", "nodes": [ { "id": 5, "name": "Path of Exile 2", "app_id": "steam_app_2694490" } ] }"#;
        assert_eq!(game_window(tree).unwrap().map(|(_, w)| w.class).as_deref(), Some("steam_app_2694490"));
    }

    #[test]
    fn no_game_window() {
        assert_eq!(game_window(r#"{ "id": 1, "name": "root", "nodes": [] }"#).unwrap(), None);
    }

    #[test]
    fn malformed_tree() {
        for tree in ["", "not json", "42", r#"{ "name": "root" }"#] {
            assert!(game_window(tree).is_err(), "{tree:?}");
        }
    }
}

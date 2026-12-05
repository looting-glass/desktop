//! Keys on Hyprland: Ctrl+C through its `send_shortcut` dispatcher, and chat lines through its
//! virtual keyboard. Hyprland's portal has no RemoteDesktop, but its dispatcher can send a key
//! combination straight to the game window.

use super::virtual_keyboard;
use crate::chat;
use crate::platform::linux::hyprland::{GameAction, dispatch};
use anyhow::{Context, Result};

/// The dispatcher sends key combinations, not text, so a chat line is typed with Hyprland's
/// virtual keyboard into the window that has the focus: the game, by now.
pub async fn send_chat(steps: Vec<chat::Step>) -> Result<()> {
    tokio::task::spawn_blocking(move || virtual_keyboard::send_chat(&steps)).await?
}

pub async fn send_copy() -> Result<()> {
    dispatch(GameAction::SendCopy).await.context("Could not send Ctrl+C to the game — is Path of Exile running?")
}

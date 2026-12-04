//! Ctrl+C through Hyprland's `send_shortcut` dispatcher. Hyprland's portal has no RemoteDesktop,
//! but its dispatcher can send a key combination straight to the game window.

use crate::platform::linux::hyprland::{GameAction, dispatch};
use anyhow::{Context, Result};

pub async fn send_copy() -> Result<()> {
    dispatch(GameAction::SendCopy).await.context("Could not send Ctrl+C to the game — is Path of Exile running?")
}

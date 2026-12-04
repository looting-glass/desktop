//! Focus the game through Hyprland's focus dispatcher.

use crate::platform::linux::hyprland::{GameAction, dispatch};

pub async fn focus_game() {
    if let Err(e) = dispatch(GameAction::FocusGame).await {
        log::warn!("could not refocus the game via Hyprland: {e:#}");
    }
}

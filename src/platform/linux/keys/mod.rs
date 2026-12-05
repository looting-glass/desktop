//! Sending keys to the game: Ctrl+C, which copies the hovered item, and the keys that paste into it
//! (`game_paste`).

mod hyprctl;
mod remote_desktop;
mod virtual_keyboard;

use super::facts::Facts;
use super::select::Role;
use anyhow::Result;
use std::time::Duration;

/// Linux input event codes (`linux/input-event-codes.h`), which the portal and the virtual
/// keyboard both take.
///
/// Our Ctrl is the right one: the player's shortcut (Ctrl+D) usually still holds Left Ctrl. The
/// compositor keeps one set of held keys, so our press of the same key was dropped as a repeat, or
/// ended when the player let go of theirs, and the game got a bare C (it opens the Character
/// panel). Sending a release of their keys first didn't help in game. Right Ctrl is a key of its
/// own, so the game sees it go down and stay down. With Alt+D the game reads Ctrl+Alt+C, the
/// advanced description, which `item.rs` parses as well.
const KEY_RIGHTCTRL: u32 = 97;
const KEY_C: u32 = 46;
const KEY_ENTER: u32 = 28;
const KEY_A: u32 = 30;
const KEY_V: u32 = 47;

/// Ctrl+C as key events in order: (key, pressed).
const COPY_CHORD: [(u32, bool); 4] = [(KEY_RIGHTCTRL, true), (KEY_C, true), (KEY_C, false), (KEY_RIGHTCTRL, false)];

/// Ctrl+A, which selects what's in the chat or search box: (key, pressed).
const SELECT_ALL_CHORD: [(u32, bool); 4] = [(KEY_RIGHTCTRL, true), (KEY_A, true), (KEY_A, false), (KEY_RIGHTCTRL, false)];
/// Ctrl+V, which pastes over it: (key, pressed).
const PASTE_CHORD: [(u32, bool); 4] = [(KEY_RIGHTCTRL, true), (KEY_V, true), (KEY_V, false), (KEY_RIGHTCTRL, false)];

/// Games often sample key state once per frame, so space key events out by more than a frame.
const KEY_GAP: Duration = Duration::from_millis(25);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySender {
    /// Hyprland's `send_shortcut` dispatcher, aimed at the game window itself.
    Hyprctl,
    /// The RemoteDesktop portal's virtual keyboard (KDE, GNOME), typing into the focused window.
    RemoteDesktop,
    /// A `zwp_virtual_keyboard_v1` keyboard (Sway, Umbriel, other wlroots-style compositors),
    /// typing into the focused window.
    VirtualKeyboard,
}

impl Role for KeySender {
    // The portal goes before the protocol: it's what KDE and GNOME offer apps for sending keys
    // (the user approves it once), and KDE's tested setup relies on it.
    const PRIORITY: &'static [Self] = &[Self::Hyprctl, Self::RemoteDesktop, Self::VirtualKeyboard];

    fn available(self, facts: &Facts) -> bool {
        match self {
            Self::Hyprctl => facts.hyprland_ipc,
            Self::RemoteDesktop => facts.remote_desktop_portal.is_some(),
            Self::VirtualKeyboard => facts.has_global("zwp_virtual_keyboard_manager_v1"),
        }
    }
}

impl KeySender {
    /// How the settings window and the docs name it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Hyprctl => "hyprctl",
            Self::RemoteDesktop => "remote desktop portal",
            Self::VirtualKeyboard => "virtual keyboard",
        }
    }

    /// Get ready before the first price check, where that takes a while.
    pub fn warm_up(self) {
        match self {
            Self::Hyprctl | Self::VirtualKeyboard => {}
            Self::RemoteDesktop => {
                tokio::spawn(remote_desktop::warm_up());
            }
        }
    }

    /// Press a paste's steps in the game, which has the focus.
    pub async fn send_steps(self, steps: Vec<crate::game_paste::Step>) -> Result<()> {
        match self {
            Self::RemoteDesktop => remote_desktop::send_steps(&steps).await,
            // Hyprland's dispatcher sends one key combination at a time, with no pauses between
            // them, so pastes go through its virtual keyboard like on other wlroots desktops.
            Self::Hyprctl | Self::VirtualKeyboard => tokio::task::spawn_blocking(move || virtual_keyboard::send_steps(&steps)).await?,
        }
    }

    pub async fn send_copy(self) -> Result<()> {
        match self {
            Self::Hyprctl => hyprctl::send_copy().await,
            Self::RemoteDesktop => remote_desktop::send_copy().await,
            Self::VirtualKeyboard => tokio::task::spawn_blocking(virtual_keyboard::send_copy).await?,
        }
    }
}

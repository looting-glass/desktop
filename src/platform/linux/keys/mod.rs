//! Sending keys to the game: Ctrl+C, which copies the hovered item, and chat lines.

mod hyprctl;
mod remote_desktop;
mod virtual_keyboard;

use super::facts::Facts;
use super::select::Role;
use anyhow::Result;
use std::time::Duration;

/// Linux input event codes (`linux/input-event-codes.h`), which the portal and the virtual
/// keyboard both take.
const KEY_LEFTCTRL: u32 = 29;
const KEY_C: u32 = 46;
const KEY_ENTER: u32 = 28;
const KEY_A: u32 = 30;

/// Ctrl+C as key events in order: (key, pressed).
const COPY_CHORD: [(u32, bool); 4] = [(KEY_LEFTCTRL, true), (KEY_C, true), (KEY_C, false), (KEY_LEFTCTRL, false)];

/// Ctrl+A, which selects what's in the chat box: (key, pressed).
const SELECT_ALL_CHORD: [(u32, bool); 4] = [(KEY_LEFTCTRL, true), (KEY_A, true), (KEY_A, false), (KEY_LEFTCTRL, false)];

/// The X keysym that types `c`: Latin-1 characters are their own code, everything else is
/// Unicode's code with `0x0100_0000` set (as xkbcommon's `xkb_utf32_to_keysym` maps them).
fn keysym(c: char) -> u32 {
    match u32::from(c) {
        code @ (0x20..=0x7e | 0xa0..=0xff) => code,
        code => 0x0100_0000 | code,
    }
}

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

    /// Type a chat line's steps into the game, which has the focus.
    pub async fn send_chat(self, steps: Vec<crate::chat::Step>) -> Result<()> {
        match self {
            Self::Hyprctl => hyprctl::send_chat(steps).await,
            Self::RemoteDesktop => remote_desktop::send_chat(&steps).await,
            Self::VirtualKeyboard => tokio::task::spawn_blocking(move || virtual_keyboard::send_chat(&steps)).await?,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keysyms_for_typed_text() {
        assert_eq!(keysym('/'), 0x2f);
        assert_eq!(keysym('a'), 0x61);
        assert_eq!(keysym('A'), 0x41);
        assert_eq!(keysym(' '), 0x20);
        assert_eq!(keysym('é'), 0xe9, "Latin-1");
        assert_eq!(keysym('ł'), 0x0100_0142, "beyond Latin-1");
    }
}

//! Reading what the game copied, and putting text where the game pastes it from (`game_paste`). The
//! overlay doesn't have keyboard focus meanwhile, and Wayland only lets a focused window use the
//! clipboard, so this needs a protocol for clipboard managers.

mod data_control;

use super::facts::Facts;
use super::select::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clipboard {
    /// The ext or wlr data-control protocol (KDE, wlroots compositors, Hyprland).
    DataControl,
}

impl Role for Clipboard {
    const PRIORITY: &'static [Self] = &[Self::DataControl];

    fn available(self, facts: &Facts) -> bool {
        match self {
            Self::DataControl => {
                facts.has_global("ext_data_control_manager_v1") || facts.has_global("zwlr_data_control_manager_v1")
            }
        }
    }
}

impl crate::platform::game_clipboard::TextClipboard for Clipboard {
    fn read(self) -> Option<String> {
        Clipboard::read(self)
    }
    fn write(self, text: &str) -> anyhow::Result<()> {
        Clipboard::write(self, text)
    }
    fn clear(self) {
        Clipboard::clear(self)
    }
}

impl Clipboard {
    /// How the settings window and the docs name it.
    pub fn label(self) -> &'static str {
        match self {
            Self::DataControl => "data-control",
        }
    }

    /// Empty the clipboard. Blocking.
    pub fn clear(self) {
        match self {
            Self::DataControl => data_control::clear(),
        }
    }

    /// Put `text` on the clipboard. Blocking.
    pub fn write(self, text: &str) -> anyhow::Result<()> {
        match self {
            Self::DataControl => data_control::write(text),
        }
    }

    /// The clipboard's text, if it holds any. Blocking.
    pub fn read(self) -> Option<String> {
        match self {
            Self::DataControl => data_control::read(),
        }
    }
}

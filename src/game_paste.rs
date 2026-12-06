//! Text that goes into the game by pasting: a chat command's line into the chat box, or a stash
//! search into the stash's search box. The text goes on the clipboard, a few keys paste it, and the
//! player's own clipboard text comes back (`platform::game_clipboard`). The game takes no text from other
//! programs, so it goes in as a player would put it; pasted, it arrives exactly, whatever the
//! keyboard layout (typed, `/` on a Swedish layout came out as `7`). One key press pastes once, as
//! GGG's rules for tools ask. What to paste and which keys is decided here and by its makers
//! (`chat::paste`, `stash_search::paste`); the key senders (`platform`) only press them.

use std::time::Duration;

/// Text to paste into the game, and the keys that put it where it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paste {
    pub text: String,
    pub steps: Vec<Step>,
}

/// One step of pasting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Waits this long before the next step.
    Wait(Duration),
    /// Enter, which a chat command presses to open the chat box and to send its line.
    Enter,
    /// Ctrl+A: selects what's in the box, so the pasted text replaces it.
    SelectAll,
    /// Ctrl+V, with the text on the clipboard.
    Paste,
}

/// The shortcut fires while its keys are still down; a moment later they're let go, so the keys we
/// press aren't read with the player's own (Ctrl+Enter starts a whisper reply in the game).
pub const KEYS_LET_GO: Duration = Duration::from_millis(250);

/// How long the game takes to read the clipboard after Ctrl+V, before the player's own clipboard
/// text is put back (Awakened PoE Trade waits 120 ms too).
pub const CLIPBOARD_READ: Duration = Duration::from_millis(120);

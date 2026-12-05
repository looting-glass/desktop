//! Chat commands: shortcuts that send one line to the game's chat, such as `/hideout`. One key
//! press sends one line, as GGG's rules for tools ask. The game takes no commands from other
//! programs, so the line goes in as a player would put it: open the chat, paste, Enter. What the
//! keys are is decided here; the key senders (`platform`) only press them, around putting the line
//! on the clipboard and the player's own text back.

use crate::config::{Game, OwnCommand};
use anyhow::{Result, bail};
use std::time::Duration;

/// A chat command the app knows, bound like the other shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltIn {
    /// The name the desktop and `lootingglass trigger` know it by.
    pub id: &'static str,
    pub description: &'static str,
    pub line: &'static str,
    /// The games that have it.
    pub games: &'static [Game],
}

/// The built-in chat commands, in settings order.
pub const BUILT_IN: &[BuiltIn] = &[
    BuiltIn { id: "hideout", description: "Go to hideout", line: "/hideout", games: &Game::ALL },
    BuiltIn { id: "kingsmarch", description: "Go to Kingsmarch", line: "/kingsmarch", games: &[Game::Poe1] },
    BuiltIn { id: "menagerie", description: "Go to the menagerie", line: "/menagerie", games: &[Game::Poe1] },
    BuiltIn { id: "exit", description: "Leave to character selection", line: "/exit", games: &Game::ALL },
];

/// What the shortcut `id` sends to the chat in `game`: a built-in command, or one of the
/// player's own (`own`, from `[[chat.commands]]`).
pub fn line_for(id: &str, game: Game, own: &[OwnCommand]) -> Result<String> {
    if let Some(command) = BUILT_IN.iter().find(|c| c.id == id) {
        if !command.games.contains(&game) {
            bail!("{} is a {} command, so it wasn't sent to {}.", command.description, game.other().label(), game.label());
        }
        return Ok(command.line.to_string());
    }
    match own.iter().find(|c| c.id == id) {
        Some(command) => Ok(command.line.clone()),
        None => bail!("There's no chat command {id:?} any more."),
    }
}

/// The shortcut fires while its keys are still down; a moment later they're let go, so Enter isn't
/// read as Ctrl+Enter (which starts a whisper reply in the game) or the line typed with Ctrl held.
pub const KEYS_LET_GO: Duration = Duration::from_millis(250);
/// The game opens its chat box on Enter, a frame or a few later; text typed before that would be
/// read as hotkeys.
pub const CHAT_OPENS: Duration = Duration::from_millis(100);

/// How long the game takes to read the clipboard after Ctrl+V, before the player's own clipboard
/// text is put back (Awakened PoE Trade waits 120 ms too).
pub const CLIPBOARD_READ: Duration = Duration::from_millis(120);

/// One step of sending a chat line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Waits this long before the next step.
    Wait(Duration),
    /// Enter: opens the chat box, and later sends the line.
    Enter,
    /// Ctrl+A: selects whatever was left in the chat box, so the line replaces it.
    SelectAll,
    /// Ctrl+V, with the line on the clipboard: the game takes the line exactly, whatever the
    /// keyboard layout (typed, `/` on a Swedish layout came out as `7`).
    Paste,
}

/// The steps that send `line` to the chat, or why it can't be sent.
pub fn chat_steps(line: &str) -> Result<Vec<Step>> {
    if line.trim().is_empty() {
        bail!("The chat command is empty.");
    }
    if line.contains(['\n', '\r']) {
        bail!("A chat command is one line: a line break would send a second message from the same key press.");
    }
    Ok(vec![Step::Wait(KEYS_LET_GO), Step::Enter, Step::Wait(CHAT_OPENS), Step::SelectAll, Step::Paste, Step::Enter])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_chat_replaces_what_was_there_and_sends() {
        let steps = chat_steps("/hideout").unwrap();
        let expected = [
            Step::Wait(KEYS_LET_GO),
            Step::Enter,
            Step::Wait(CHAT_OPENS),
            Step::SelectAll,
            Step::Paste,
            Step::Enter,
        ];
        assert_eq!(steps, expected);
    }

    #[test]
    fn one_press_sends_one_line() {
        // A line break would send the rest as a second message.
        assert!(chat_steps("/hideout\n/exit").is_err());
        assert!(chat_steps("/hideout\r").is_err());
        assert!(chat_steps("").is_err());
        assert!(chat_steps("   ").is_err());
    }

    fn own() -> Vec<OwnCommand> {
        vec![OwnCommand { id: "chat-1".into(), line: "/afk back in 5".into() }]
    }

    #[test]
    fn built_in_commands_send_their_line() {
        assert_eq!(line_for("hideout", Game::Poe2, &own()).unwrap(), "/hideout");
        assert_eq!(line_for("kingsmarch", Game::Poe1, &own()).unwrap(), "/kingsmarch");
    }

    #[test]
    fn a_command_for_the_other_game_isnt_sent() {
        let e = line_for("menagerie", Game::Poe2, &own()).unwrap_err().to_string();
        assert_eq!(e, "Go to the menagerie is a Path of Exile command, so it wasn't sent to Path of Exile 2.");
    }

    #[test]
    fn own_commands_send_the_players_line_in_either_game() {
        for game in Game::ALL {
            assert_eq!(line_for("chat-1", game, &own()).unwrap(), "/afk back in 5");
        }
        assert!(line_for("chat-2", Game::Poe1, &own()).is_err(), "deleted or never made");
    }
}

//! Every global shortcut, once, in settings order: what the desktop registers (`platform`), what
//! Windows registers itself, and what *Settings → Shortcuts* lists, in its sections.

use crate::Event;
use crate::chat;
use crate::config::{Game, OwnCommand};

/// A part of *Settings → Shortcuts*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Section {
    PriceCheck,
    Windows,
    ChatCommands,
}

/// One of our global shortcuts.
#[derive(Debug, Clone, PartialEq)]
pub struct Shortcut {
    /// The name the desktop and `lootingglass trigger` know it by.
    pub id: String,
    /// Shown in the desktop's settings and ours.
    pub description: String,
    pub section: Section,
    /// What it asks the app to do.
    pub event: Event,
    /// The key it gets unless the player picks one, in the portal's notation ("CTRL+D").
    pub default_keys: Option<&'static str>,
    pub kind: Kind,
}

/// What sort of shortcut it is, for how Settings shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One of the app's actions.
    App,
    /// A built-in chat command: its line ("/hideout"), and the one game that has it, if only one.
    Chat { line: &'static str, only_in: Option<Game> },
    /// One of the player's own chat commands, whose line is its description.
    OwnChat,
}

/// Every shortcut, the player's own chat commands (`own`) last.
pub fn all(own: &[OwnCommand]) -> Vec<Shortcut> {
    let fixed = FIXED.iter().map(|&(id, description, section, ref event, default_keys)| Shortcut {
        id: id.into(),
        description: description.into(),
        section,
        event: event.clone(),
        default_keys,
        kind: Kind::App,
    });
    let built_in = chat::BUILT_IN.iter().map(|c| {
        let only_in = match c.games {
            [game] => Some(*game),
            _ => None,
        };
        chat_shortcut(c.id, c.description, Kind::Chat { line: c.line, only_in })
    });
    let own = own.iter().map(|c| chat_shortcut(&c.id, &c.line, Kind::OwnChat));
    fixed.chain(built_in).chain(own).collect()
}

fn chat_shortcut(id: &str, description: &str, kind: Kind) -> Shortcut {
    Shortcut { id: id.into(), description: description.into(), section: Section::ChatCommands, event: Event::Chat(id.into()), default_keys: None, kind }
}

/// The shortcuts that aren't chat commands: (id, description, section, event, default keys).
const FIXED: &[(&str, &str, Section, Event, Option<&str>)] = &[
    ("price-check", "Price check hovered item", Section::PriceCheck, Event::PriceCheck, Some("CTRL+D")),
    ("item-info", "Open hovered item on poedb or the wiki", Section::PriceCheck, Event::OpenItemInfo, None),
    ("hide-overlay", "Hide price overlay", Section::PriceCheck, Event::HideOverlay, None),
    ("toggle-game", "Switch between PoE 1 and PoE 2", Section::PriceCheck, Event::ToggleGame, None),
    ("paste-stash-search", "Paste stash search", Section::PriceCheck, Event::PasteStashSearch, None),
    ("currency", "Currency prices", Section::Windows, Event::OpenCurrency, Some("CTRL+SHIFT+D")),
    ("manual-check", "Manual price check", Section::Windows, Event::OpenManual, None),
    ("settings", "Looting Glass settings", Section::Windows, Event::OpenSettings, None),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn own() -> Vec<OwnCommand> {
        vec![OwnCommand { id: "chat-3".into(), line: "/afk back in 5".into() }]
    }

    #[test]
    fn sections_in_settings_order() {
        let ids: Vec<(String, Section)> = all(&own()).into_iter().map(|s| (s.id, s.section)).collect();
        let expected = [
            ("price-check", Section::PriceCheck),
            ("item-info", Section::PriceCheck),
            ("hide-overlay", Section::PriceCheck),
            ("toggle-game", Section::PriceCheck),
            ("paste-stash-search", Section::PriceCheck),
            ("currency", Section::Windows),
            ("manual-check", Section::Windows),
            ("settings", Section::Windows),
            ("hideout", Section::ChatCommands),
            ("kingsmarch", Section::ChatCommands),
            ("menagerie", Section::ChatCommands),
            ("exit", Section::ChatCommands),
            ("chat-3", Section::ChatCommands),
        ];
        assert_eq!(ids, expected.map(|(id, section)| (id.to_string(), section)));
    }

    #[test]
    fn chat_commands_send_their_id_and_own_ones_read_as_their_line() {
        let list = all(&own());
        let find = |id: &str| list.iter().find(|s| s.id == id).unwrap();
        assert_eq!(find("hideout").event, Event::Chat("hideout".into()));
        assert_eq!((find("chat-3").event.clone(), find("chat-3").description.as_str()), (Event::Chat("chat-3".into()), "/afk back in 5"));
        assert_eq!(find("price-check").default_keys, Some("CTRL+D"));
        assert_eq!(find("hideout").default_keys, None, "chat commands start unassigned");
        assert_eq!(find("hideout").kind, Kind::Chat { line: "/hideout", only_in: None });
        assert_eq!(find("kingsmarch").kind, Kind::Chat { line: "/kingsmarch", only_in: Some(Game::Poe1) });
        assert_eq!(find("chat-3").kind, Kind::OwnChat);
        assert_eq!(find("price-check").kind, Kind::App);
        assert_eq!(find("paste-stash-search").event, Event::PasteStashSearch);
        assert_eq!(find("paste-stash-search").default_keys, None, "unassigned, like the chat commands");
    }

    #[test]
    fn ids_are_unique() {
        let list = all(&own());
        let ids: std::collections::HashSet<_> = list.iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), list.len());
    }
}

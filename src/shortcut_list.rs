//! Every global shortcut, once, in settings order: what the desktop registers (`platform`), what
//! Windows registers itself, and what *Settings → Shortcuts* lists, in its sections.

use crate::Event;
use crate::chat;
use crate::config::{Game, OwnCommand};
use crate::named_enum::named_enum;

/// A part of *Settings → Shortcuts*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    PriceCheck,
    Windows,
    ChatCommands,
}

// The keys `ShortcutsPage.qml` lists its sections by.
named_enum!(Section, "shortcut section", {
    PriceCheck => "price-check",
    Windows => "windows",
    ChatCommands => "chat-commands",
});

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
    pub scope: Scope,
}

/// Where a shortcut takes its keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scope {
    /// Only while the game (or Looting Glass's overlay) is in front: it acts on the game, and
    /// elsewhere its keys stay the other programs' (F5 reloads a web page).
    Game,
    /// Everywhere, such as opening a window of Looting Glass's.
    Anywhere,
}

// Windows registers hotkeys by it; on Linux the portal's sessions do the same (`portal::Layout`).
#[cfg(any(windows, test))]
impl Scope {
    /// Whether a shortcut of this scope takes its keys now.
    pub fn active(self, game_in_front: bool) -> bool {
        self == Scope::Anywhere || game_in_front
    }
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
    let fixed = FIXED.iter().map(|f| Shortcut {
        id: f.id.into(),
        description: f.description.into(),
        section: f.section,
        event: f.event.clone(),
        default_keys: f.default_keys,
        kind: Kind::App,
        scope: f.scope,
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

/// A shortcut as *Settings → Shortcuts* lists it, with its keys.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortcutRow {
    pub id: String,
    pub description: String,
    /// The part of *Settings → Shortcuts* it's listed in.
    pub section: Section,
    /// A built-in chat command's line ("/hideout"), or empty.
    pub line: String,
    /// "PoE 1" for a chat command only that game has, or empty.
    pub only_in: String,
    /// One of the player's own chat commands, which Settings lists from the config to edit.
    pub own: bool,
    /// It acts on the game (`Scope::Game`).
    pub in_game: bool,
    /// "Ctrl+D", or empty when unassigned.
    pub keys: String,
}

impl ShortcutRow {
    /// A row for each shortcut in settings order, the player's chat commands (`own`) included,
    /// with the keys `keys_of` gives it.
    pub fn list(own: &[OwnCommand], keys_of: impl Fn(&Shortcut) -> String) -> Vec<ShortcutRow> {
        all(own)
            .into_iter()
            .map(|shortcut| {
                let keys = keys_of(&shortcut);
                ShortcutRow::new(shortcut, keys)
            })
            .collect()
    }

    fn new(shortcut: Shortcut, keys: String) -> ShortcutRow {
        let (line, only_in) = match shortcut.kind {
            Kind::Chat { line, only_in } => (line, only_in.map(|game| game.short()).unwrap_or_default()),
            Kind::App | Kind::OwnChat => ("", ""),
        };
        ShortcutRow {
            own: shortcut.kind == Kind::OwnChat,
            in_game: shortcut.scope == Scope::Game,
            line: line.into(),
            only_in: only_in.into(),
            id: shortcut.id,
            description: shortcut.description,
            section: shortcut.section,
            keys,
        }
    }
}

fn chat_shortcut(id: &str, description: &str, kind: Kind) -> Shortcut {
    Shortcut {
        id: id.into(),
        description: description.into(),
        section: Section::ChatCommands,
        event: Event::Chat(id.into()),
        default_keys: None,
        kind,
        scope: Scope::Game,
    }
}

/// A shortcut that isn't a chat command, as `FIXED` lists it.
struct Fixed {
    id: &'static str,
    description: &'static str,
    section: Section,
    event: Event,
    default_keys: Option<&'static str>,
    scope: Scope,
}

/// The shortcuts that aren't chat commands.
const FIXED: &[Fixed] = &[
    Fixed {
        id: "price-check",
        description: "Price check hovered item",
        section: Section::PriceCheck,
        event: Event::PriceCheck,
        default_keys: Some("CTRL+D"),
        scope: Scope::Game,
    },
    Fixed {
        id: "item-info",
        description: "Open hovered item on poedb or the wiki",
        section: Section::PriceCheck,
        event: Event::OpenItemInfo,
        default_keys: None,
        scope: Scope::Game,
    },
    Fixed {
        id: "hide-overlay",
        description: "Hide price overlay",
        section: Section::PriceCheck,
        event: Event::HideOverlay,
        default_keys: None,
        scope: Scope::Anywhere,
    },
    Fixed {
        id: "toggle-game",
        description: "Switch between PoE 1 and PoE 2",
        section: Section::PriceCheck,
        event: Event::ToggleGame,
        default_keys: None,
        scope: Scope::Anywhere,
    },
    Fixed {
        id: "paste-stash-search",
        description: "Paste stash search",
        section: Section::PriceCheck,
        event: Event::PasteStashSearch,
        default_keys: None,
        scope: Scope::Game,
    },
    Fixed {
        id: "currency",
        description: "Currency prices",
        section: Section::Windows,
        event: Event::OpenCurrency,
        default_keys: Some("CTRL+SHIFT+D"),
        scope: Scope::Anywhere,
    },
    Fixed {
        id: "manual-check",
        description: "Manual price check",
        section: Section::Windows,
        event: Event::OpenManual,
        default_keys: None,
        scope: Scope::Anywhere,
    },
    Fixed {
        id: "settings",
        description: "Looting Glass settings",
        section: Section::Windows,
        event: Event::OpenSettings,
        default_keys: None,
        scope: Scope::Anywhere,
    },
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
    fn shortcuts_that_act_on_the_game_work_only_while_it_is_in_front() {
        let list = all(&own());
        let in_game: Vec<&str> = list.iter().filter(|s| s.scope == Scope::Game).map(|s| s.id.as_str()).collect();
        assert_eq!(
            in_game,
            ["price-check", "item-info", "paste-stash-search", "hideout", "kingsmarch", "menagerie", "exit", "chat-3"],
            "the window ones (currency, manual check, settings, switch game, hide overlay) work anywhere"
        );
    }

    #[test]
    fn game_shortcuts_take_their_keys_only_while_the_game_is_in_front() {
        assert!(Scope::Game.active(true));
        assert!(!Scope::Game.active(false), "F5 reloads the web page then");
        assert!(Scope::Anywhere.active(true) && Scope::Anywhere.active(false));
    }

    #[test]
    fn settings_lists_each_shortcut_with_its_keys_and_what_marks_it() {
        let rows = ShortcutRow::list(&own(), |s| if s.id == "chat-3" { "F7".into() } else { String::new() });
        let find = |id: &str| rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(
            find("kingsmarch"),
            &ShortcutRow {
                id: "kingsmarch".into(),
                description: "Go to Kingsmarch".into(),
                section: Section::ChatCommands,
                line: "/kingsmarch".into(),
                only_in: "PoE 1".into(),
                own: false,
                in_game: true,
                keys: String::new(),
            }
        );
        let afk = find("chat-3");
        assert_eq!((afk.description.as_str(), afk.line.as_str(), afk.own, afk.keys.as_str()), ("/afk back in 5", "", true, "F7"));
        let currency = find("currency");
        assert_eq!((currency.section, currency.in_game, currency.own), (Section::Windows, false, false));
        assert_eq!(rows.len(), all(&own()).len(), "one row per shortcut");
    }

    #[test]
    fn sections_go_by_the_keys_settings_lists_them_by() {
        assert_eq!(Section::ALL.map(Section::name), ["price-check", "windows", "chat-commands"]);
    }

    #[test]
    fn ids_are_unique() {
        let list = all(&own());
        let ids: std::collections::HashSet<_> = list.iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), list.len());
    }
}

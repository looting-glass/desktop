//! Which game a price check is for, from what was seen of the game window and the item.

use crate::config::Game;
use crate::item::Item;
use crate::platform::GameWindow;

/// Steam's app ids, which are the game windows' class (app id under Wayland) when run from Steam.
pub const STEAM_APPS: [(&str, Game); 2] = [("238960", Game::Poe1), ("2694490", Game::Poe2)];

/// The game, when the window or the item tells; `None` leaves it to the game picked in Settings.
pub fn game(window: Option<&GameWindow>, item: &Item) -> Option<Game> {
    window.and_then(from_window).or_else(|| from_item_class(&item.class))
}

/// The game to switch to for a check, when the window or the item names one other than `current`.
pub fn switch_to(window: Option<&GameWindow>, item: &Item, current: Game) -> Option<Game> {
    game(window, item).filter(|&game| game != current)
}

/// Item classes ("Item Class: Waystones") only one of the games has.
const ONE_GAME_CLASSES: &[(&str, Game)] = &[
    ("Maps", Game::Poe1),
    ("Divination Cards", Game::Poe1),
    ("Blueprints", Game::Poe1),
    ("Contracts", Game::Poe1),
    ("Waystones", Game::Poe2),
    ("Charms", Game::Poe2),
];

fn from_item_class(class: &str) -> Option<Game> {
    ONE_GAME_CLASSES.iter().find(|(c, _)| *c == class).map(|&(_, game)| game)
}

/// Steam's app id, where the window has one; otherwise the title, which is the game's name exactly
/// (on Windows both games share the class `POEWindowClass`, and so do standalone clients).
pub fn from_window(window: &GameWindow) -> Option<Game> {
    let steam_app = window.class.strip_prefix("steam_app_");
    match STEAM_APPS.iter().find(|&&(id, _)| Some(id) == steam_app) {
        Some(&(_, game)) => Some(game),
        None => Game::ALL.into_iter().find(|game| game.label() == window.title),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::parse;

    fn window(class: &str, title: &str) -> GameWindow {
        GameWindow { class: class.into(), title: title.into() }
    }

    #[test]
    fn switches_only_to_another_game_it_can_tell() {
        let poe2 = window("steam_app_2694490", "Path of Exile 2");
        assert_eq!(switch_to(Some(&poe2), &Item::default(), Game::Poe1), Some(Game::Poe2));
        assert_eq!(switch_to(Some(&poe2), &Item::default(), Game::Poe2), None, "already the current game");
        assert_eq!(switch_to(None, &Item::default(), Game::Poe1), None, "can't tell: the configured game stays");
    }

    #[test]
    fn steam_app_id_names_the_game() {
        let boots = Item::default();
        assert_eq!(game(Some(&window("steam_app_238960", "")), &boots), Some(Game::Poe1));
        assert_eq!(game(Some(&window("steam_app_2694490", "")), &boots), Some(Game::Poe2));
    }

    #[test]
    fn title_names_the_game_when_the_class_is_shared() {
        let boots = Item::default();
        assert_eq!(game(Some(&window("POEWindowClass", "Path of Exile")), &boots), Some(Game::Poe1));
        assert_eq!(game(Some(&window("POEWindowClass", "Path of Exile 2")), &boots), Some(Game::Poe2));
        assert_eq!(game(Some(&window("firefox", "Trade - Path of Exile — Mozilla Firefox")), &boots), None);
    }

    fn sample(text: &str) -> Item {
        parse(text).unwrap()
    }

    #[test]
    fn item_class_of_one_game_names_it_without_a_window() {
        assert_eq!(game(None, &sample(include_str!("../dev/waystone-poe2.txt"))), Some(Game::Poe2));
        assert_eq!(game(None, &sample(include_str!("../dev/map.txt"))), Some(Game::Poe1));
        // Both games have boots, rings and currency.
        for text in [include_str!("../dev/boots.txt"), include_str!("../dev/ring-poe2.txt"), include_str!("../dev/divine.txt")] {
            assert_eq!(game(None, &sample(text)), None);
        }
    }

    #[test]
    fn the_window_goes_before_the_item() {
        let waystone = sample(include_str!("../dev/waystone-poe2.txt"));
        assert_eq!(game(Some(&window("steam_app_238960", "Path of Exile")), &waystone), Some(Game::Poe1));
        assert_eq!(game(Some(&window("firefox", "Mozilla Firefox")), &waystone), Some(Game::Poe2));
    }
}

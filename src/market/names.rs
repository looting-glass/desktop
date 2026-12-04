//! Names for the item ids of GGG's Currency Exchange history, which names items only by their
//! game data path ("Metadata/Items/Currency/CurrencyModValues" is a Divine Orb). GGG doesn't
//! publish the names, so `names-poe1.tsv` and `names-poe2.tsv` are generated from RePoE's export
//! of the game data by `dev/exchange_names.py`, and refreshed when a league adds currency.

use crate::config::Game;
use std::collections::HashMap;
use std::sync::LazyLock;

/// What every id starts with; the tables leave it out.
const PREFIX: &str = "Metadata/Items/";

static TABLES: LazyLock<[HashMap<&'static str, &'static str>; Game::ALL.len()]> = LazyLock::new(|| {
    [parse(include_str!("names-poe1.tsv")), parse(include_str!("names-poe2.tsv"))]
});

/// `id<TAB>name` lines, ids without the prefix.
fn parse(table: &'static str) -> HashMap<&'static str, &'static str> {
    table.lines().filter_map(|line| line.split_once('\t')).collect()
}

/// The name of exchange item `id`, None for one the table doesn't know yet (a new league's).
pub fn name(game: Game, id: &str) -> Option<&'static str> {
    TABLES[game as usize].get(id.strip_prefix(PREFIX)?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_games_name_their_currency() {
        for game in Game::ALL {
            assert_eq!(name(game, "Metadata/Items/Currency/CurrencyModValues"), Some("Divine Orb"));
            assert_eq!(name(game, "Metadata/Items/Currency/CurrencyRerollRare"), Some("Chaos Orb"));
        }
        assert_eq!(name(Game::Poe1, "Metadata/Items/Currency/CurrencyRerollMagic"), Some("Orb of Alteration"));
    }

    #[test]
    fn unknown_ids_have_no_name() {
        assert_eq!(name(Game::Poe2, "Metadata/Items/Currency/NotYetInTheTable"), None);
        assert_eq!(name(Game::Poe2, "Currency/CurrencyModValues"), None, "without the prefix");
    }
}

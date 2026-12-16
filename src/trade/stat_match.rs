//! Which trade stat an item's mod is. The trade site lists most stats as the game writes them, but
//! PoE 2's list words some differently: "# to maximum Mana" for "+13 to maximum Mana", and only
//! "#% increased Pack Size" for "19% reduced Pack Size".

use super::game_data::GameData;
use crate::config::Game;
use crate::item::Mod;
use std::borrow::Cow;

/// The most lines PoE 2's list writes one stat over.
const MOST_LINES: usize = 4;

/// `mods` as the trade stats they are: the lines of a stat listed over several, such as a PoE 2
/// tablet's "Adds an Otherworldy Breach to a Map" and "5 uses remaining", are one mod.
pub(super) fn stat_mods<'m>(mods: &'m [Mod], game: Game, data: &GameData) -> Vec<Cow<'m, Mod>> {
    // Seen in PoE 2's list only, like the spellings below.
    let most_lines = if game == Game::Poe2 { MOST_LINES } else { 1 };
    let mut stats = Vec::new();
    let mut rest = mods;
    while let Some(first) = rest.first() {
        let joined = (2..=most_lines.min(rest.len()))
            .rev()
            .map(|n| &rest[..n])
            .filter(|lines| lines.iter().all(|line| line.kind == first.kind))
            .map(|lines| (lines.len(), Mod::joined(lines)))
            .find(|(_, stat)| stat_match(stat, game, data).is_some());
        let (taken, stat) = match joined {
            Some((n, stat)) => (n, Cow::Owned(stat)),
            None => (1, Cow::Borrowed(first)),
        };
        stats.push(stat);
        rest = &rest[taken..];
    }
    stats
}

/// The trade stats a mod is, and how its numbers read against them.
pub(super) struct StatMatch<'d> {
    /// The stat ids, with whether each is the local one.
    pub ids: &'d [(String, bool)],
    /// Matched by the mod's full text, numbers included, as option stats are listed ("Added Small
    /// Passive Skills grant: 12% increased Fire Damage"): there's no roll left to compare.
    pub by_text: bool,
    /// A "reduced" mod matched to its "increased" stat, which counts the mod's numbers negative.
    pub negated: bool,
}

/// A way to find a group's stats by text in the trade data: [`GameData::stats`] or
/// [`GameData::stats_for_any_count`].
type StatLookup<'d> = fn(&'d GameData, &str, &str) -> Option<&'d [(String, bool)]>;

/// The trade stats `m` is in `data`, or none when the trade site has no stat for it.
pub(super) fn stat_match<'d>(m: &Mod, game: Game, data: &'d GameData) -> Option<StatMatch<'d>> {
    let group = m.kind.name();
    let spellings = spellings(&m.template, game);
    let listed = |lookup: StatLookup<'d>| {
        spellings.iter().find_map(|(text, negated)| Some(StatMatch { ids: lookup(data, group, text)?, by_text: false, negated: *negated }))
    };
    listed(GameData::stats)
        // Seen in PoE 2's list only, like the spellings below.
        .or_else(|| (game == Game::Poe2).then(|| listed(GameData::stats_for_any_count)).flatten())
        .or_else(|| Some(StatMatch { ids: data.stats(group, &m.text)?, by_text: true, negated: false }))
}

/// The texts the trade site may list `template` under, most exact first, each with whether the
/// mod's numbers count negative against it.
fn spellings(template: &str, game: Game) -> Vec<(String, bool)> {
    let mut spellings = vec![(template.to_string(), false)];
    // Seen in PoE 2's list only. PoE 1's keeps the leading "+", so dropping it there could match a
    // different stat.
    if game == Game::Poe2 {
        let without_plus = template.replace("+#", "#");
        let as_increased = without_plus.replacen("#% reduced ", "#% increased ", 1);
        for (text, negated) in [(without_plus, false), (as_increased, true)] {
            if spellings.iter().all(|(known, _)| *known != text) {
                spellings.push((text, negated));
            }
        }
    }
    spellings
}

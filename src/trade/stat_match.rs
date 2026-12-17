//! Which trade stat an item's mod is. The trade site lists most stats as the game writes them, but
//! PoE 2's list words some differently: "# to maximum Mana" for "+13 to maximum Mana", only
//! "#% increased Pack Size" for "19% reduced Pack Size", "an additional wave" for "5 additional
//! waves", and a tablet's two implicit lines as one stat.

use super::game_data::GameData;
use crate::config::Game;
use crate::item::Mod;
use std::borrow::Cow;

/// The trade stats a mod is, and how its numbers read against them.
pub(super) struct StatMatch<'d> {
    /// The stat ids, with whether each is the local one.
    pub ids: &'d [(String, bool)],
    /// Matched by the mod's full text, numbers included, as option stats are listed ("Added Small
    /// Passive Skills grant: 12% increased Fire Damage"): there's no roll left to compare.
    pub by_text: bool,
    /// A "reduced" mod matched to its "increased" stat.
    negated: bool,
}

impl StatMatch<'_> {
    /// What the mod's numbers are multiplied by to count as the stat does: 19% reduced is -19%
    /// increased.
    pub fn sign(&self) -> f64 {
        if self.negated { -1.0 } else { 1.0 }
    }
}

/// `mods` as the trade site's stats, each with the stats it matched, if any. The lines of a stat
/// listed over several, such as a PoE 2 tablet's "Adds an Otherworldy Breach to a Map" and "5
/// uses remaining", are one mod.
pub(super) fn mod_stats<'m, 'd>(mods: &'m [Mod], game: Game, data: &'d GameData) -> Vec<(Cow<'m, Mod>, Option<StatMatch<'d>>)> {
    let wording = Wording::of(game);
    let mut stats = Vec::new();
    let mut rest = mods;
    while let Some(first) = rest.first() {
        let joined = (2..=wording.lines_per_stat.min(rest.len()))
            .rev()
            .map(|n| &rest[..n])
            .filter(|lines| lines.iter().all(|line| line.kind == first.kind))
            .find_map(|lines| {
                let stat = Mod::joined(lines);
                let found = wording.stat_match(&stat, data)?;
                Some((lines.len(), Cow::Owned(stat), Some(found)))
            });
        let (taken, stat, found) = joined.unwrap_or_else(|| (1, Cow::Borrowed(first), wording.stat_match(first, data)));
        stats.push((stat, found));
        rest = &rest[taken..];
    }
    stats
}

/// How a game's trade stat list words its stats unlike its items do.
struct Wording {
    /// The most lines one stat is listed over.
    lines_per_stat: usize,
    /// Stats are listed without their leading "+" ("# to maximum Mana").
    drops_plus: bool,
    /// A "reduced" mod is listed only as its "increased" stat.
    reduced_as_increased: bool,
    /// A counted stat is written for one ("an additional wave", "# use remaining").
    written_for_one: bool,
}

/// A way to find a group's stats by text in the trade data: [`GameData::stats`] or
/// [`GameData::stats_for_any_count`].
type StatLookup<'d> = fn(&'d GameData, &str, &str) -> Option<&'d [(String, bool)]>;

impl Wording {
    fn of(game: Game) -> Self {
        match game {
            // Seen in PoE 2's list only. PoE 1's keeps the leading "+", so dropping it there could
            // match a different stat.
            Game::Poe1 => Wording { lines_per_stat: 1, drops_plus: false, reduced_as_increased: false, written_for_one: false },
            Game::Poe2 => Wording { lines_per_stat: 4, drops_plus: true, reduced_as_increased: true, written_for_one: true },
        }
    }

    /// The trade stats `m` is in `data`, or none when the trade site has no stat for it.
    fn stat_match<'d>(&self, m: &Mod, data: &'d GameData) -> Option<StatMatch<'d>> {
        let group = m.kind.name();
        let spellings = self.spellings(&m.template);
        let find_in = |lookup: StatLookup<'d>| {
            spellings
                .iter()
                .find_map(|(text, negated)| Some(StatMatch { ids: lookup(data, group, text)?, by_text: false, negated: *negated }))
        };
        find_in(GameData::stats)
            .or_else(|| self.written_for_one.then(|| find_in(GameData::stats_for_any_count)).flatten())
            .or_else(|| Some(StatMatch { ids: data.stats(group, &m.text)?, by_text: true, negated: false }))
    }

    /// The texts the trade site may list `template` under, most exact first, each with whether the
    /// mod's numbers count negative against it.
    fn spellings(&self, template: &str) -> Vec<(String, bool)> {
        let without_plus = if self.drops_plus { template.replace("+#", "#") } else { template.to_string() };
        let mut spellings = vec![(template.to_string(), false), (without_plus.clone(), false)];
        if self.reduced_as_increased {
            spellings.push((without_plus.replacen("#% reduced ", "#% increased ", 1), true));
        }
        // Each text once, where a rewording changed nothing.
        spellings.dedup_by(|later, earlier| later.0 == earlier.0);
        spellings
    }
}

//! Which trade stat an item's mod is. The trade site lists most stats as the game writes them, but
//! words some differently. Both games' lists have many "reduced" and "less" mods only as their
//! "increased" and "more" stat ("#% more Cooldown Recovery Rate" for "28% less"), write some stats
//! over several lines (a large cluster jewel's type, a tablet's two implicit lines), and keep the
//! numbers of a stat that never roll ("#% chance to gain Onslaught for 4 seconds on Kill"). PoE 2's
//! also has "# to maximum Mana" for "+13 to maximum Mana" and "an additional wave" for "5
//! additional waves".

use super::game_data::GameData;
use super::stat_scope::StatScope;
use crate::config::Game;
use crate::item::{Mod, NUMBER};
use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

/// A number in a trade stat's text, or the `#` of one that rolls.
static STAT_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("#|{NUMBER}")).unwrap());

/// The trade stats a mod is, and how its numbers read against them.
pub(super) struct StatMatch<'d> {
    /// The stat ids, with which items each is for.
    pub ids: &'d [(String, StatScope)],
    /// The mod's numbers that the stat rolls, as the item writes them: the 7 of "Projectiles deal
    /// 0% more Hit damage to targets in the first 3.5 metres of their movement, scaling up with
    /// distance travelled to reach 7% after 7 metres".
    pub rolls: Vec<f64>,
    /// Matched by the mod's full text, numbers included, as option stats are listed ("Added Small
    /// Passive Skills grant: 12% increased Fire Damage"): there's no roll left to compare.
    pub by_text: bool,
    /// A "reduced" or "less" mod matched to its "increased" or "more" stat.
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
    /// A counted stat is written for one ("an additional wave", "# use remaining").
    written_for_one: bool,
}

/// The words of a negative roll and of the stat both games list many of them only as: 19% reduced
/// is -19% increased. The rest, such as PoE 1's "#% reduced Flask Charges used", are listed as the
/// item writes them, so the exact text is tried first.
const NEGATIVE_AS_POSITIVE: [(&str, &str); 2] = [("#% reduced ", "#% increased "), ("#% less ", "#% more ")];

/// A way to find a group's stats by text in the trade data: [`GameData::stats`] or
/// [`GameData::stats_for_any_count`].
type StatLookup<'d> = fn(&'d GameData, &str, &str) -> Option<&'d [(String, StatScope)]>;

impl Wording {
    fn of(game: Game) -> Self {
        match game {
            // PoE 1's longest stats, of a few uniques, run to 8 lines; the common ones are two: a
            // large cluster jewel's type, a flask's immunity suffix. Dropping the "+" and writing
            // for one are seen in PoE 2's list only: PoE 1's keeps the leading "+", so dropping it
            // there could match a different stat.
            Game::Poe1 => Wording { lines_per_stat: 8, drops_plus: false, written_for_one: false },
            Game::Poe2 => Wording { lines_per_stat: 4, drops_plus: true, written_for_one: true },
        }
    }

    /// The trade stats `m` is in `data`, or none when the trade site has no stat for it.
    fn stat_match<'d>(&self, m: &Mod, data: &'d GameData) -> Option<StatMatch<'d>> {
        let group = m.kind.name();
        let spellings = self.spellings(&m.template);
        let find_in = |lookup: StatLookup<'d>| {
            spellings.iter().find_map(|(text, negated)| {
                Some(StatMatch { ids: lookup(data, group, text)?, rolls: m.values.clone(), by_text: false, negated: *negated })
            })
        };
        let with_numbers_of_its_own = || {
            spellings.iter().find_map(|(text, negated)| {
                data.texts_with_numbers(group, text).iter().find_map(|listed| {
                    let rolls = rolls_in(listed, &m.values)?;
                    Some(StatMatch { ids: data.stats(group, listed)?, rolls, by_text: false, negated: *negated })
                })
            })
        };
        find_in(GameData::stats)
            .or_else(|| self.written_for_one.then(|| find_in(GameData::stats_for_any_count)).flatten())
            .or_else(with_numbers_of_its_own)
            .or_else(|| Some(StatMatch { ids: data.stats(group, &m.text)?, rolls: Vec::new(), by_text: true, negated: false }))
    }

    /// The texts the trade site may list `template` under, most exact first, each with whether the
    /// mod's numbers count negative against it.
    fn spellings(&self, template: &str) -> Vec<(String, bool)> {
        let without_plus = if self.drops_plus { template.replace("+#", "#") } else { template.to_string() };
        let mut spellings = vec![(template.to_string(), false), (without_plus.clone(), false)];
        let positive = NEGATIVE_AS_POSITIVE.iter().map(|(negative, positive)| without_plus.replacen(negative, positive, 1));
        spellings.extend(positive.filter(|text| *text != without_plus).map(|text| (text, true)));
        // Each text once, where dropping the "+" changed nothing.
        spellings.dedup_by(|later, earlier| later.0 == earlier.0);
        spellings
    }
}

/// The numbers of a mod, `values`, that roll in the stat `listed`, if its other numbers are the
/// stat's own: "15% chance to gain Onslaught for 4 seconds on Kill" rolls 15 in "#% chance to gain
/// Onslaught for 4 seconds on Kill", and isn't the stat for 3 seconds.
fn rolls_in(listed: &str, values: &[f64]) -> Option<Vec<f64>> {
    let numbers: Vec<&str> = STAT_NUMBER.find_iter(listed).map(|n| n.as_str()).collect();
    if numbers.len() != values.len() {
        return None;
    }
    let mut rolls = Vec::new();
    for (number, &value) in numbers.iter().zip(values) {
        if *number == "#" {
            rolls.push(value);
        } else if number.parse::<f64>().ok()? != value {
            return None;
        }
    }
    Some(rolls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_numbers_a_stat_has_as_hashes_roll() {
        let onslaught = "#% chance to gain Onslaught for 4 seconds on Kill";
        assert_eq!(rolls_in(onslaught, &[15.0, 4.0]), Some(vec![15.0]));
        let far_shot = "Projectiles deal 0% more Hit damage to targets in the first 3.5 metres of their movement, scaling up with distance travelled to reach #% after 7 metres";
        assert_eq!(rolls_in(far_shot, &[0.0, 3.5, 7.0, 7.0]), Some(vec![7.0]));
        assert_eq!(rolls_in("Adds # to # Lightning Damage to Attacks per 20 Intelligence", &[1.0, 5.0, 20.0]), Some(vec![1.0, 5.0]));
    }

    #[test]
    fn a_mod_with_other_numbers_than_the_stats_own_isnt_that_stat() {
        let onslaught = "#% chance to gain Onslaught for 4 seconds on Kill";
        assert_eq!(rolls_in(onslaught, &[15.0, 3.0]), None);
        assert_eq!(rolls_in(onslaught, &[15.0]), None, "too few numbers");
        assert_eq!(rolls_in(onslaught, &[15.0, 4.0, 1.0]), None, "too many numbers");
    }

    #[test]
    fn lines_that_are_one_stat_together_match_it_before_their_own_stats() {
        // PoE 1 lists these lines as one stat and each as a stat of its own: a map mod over two,
        // a unique's over three.
        let monsters = [
            "Monsters' Action Speed cannot be modified to below Base Value",
            "Monsters' Movement Speed cannot be modified to below Base Value",
        ];
        let charges = ["Endurance", "Frenzy", "Power"].map(|charge| format!("Count as having maximum number of {charge} Charges"));
        for lines in [monsters.map(String::from).to_vec(), charges.to_vec()] {
            let mut entries: Vec<_> =
                lines.iter().enumerate().map(|(i, line)| serde_json::json!({ "id": format!("explicit.stat_{i}"), "text": line })).collect();
            entries.push(serde_json::json!({ "id": "explicit.stat_together", "text": lines.join("\n") }));
            let stats = serde_json::json!({ "result": [{ "id": "explicit", "entries": entries }] });
            let data = GameData::from_replies(stats, serde_json::json!({ "result": [] }));
            let item = crate::item::parse(&format!("Item Class: Maps\nRarity: Magic\nX Map\n--------\n{}\n", lines.join("\n"))).unwrap();
            let matched: Vec<_> =
                mod_stats(&item.mods, Game::Poe1, &data).into_iter().map(|(_, found)| found.unwrap().ids[0].0.clone()).collect();
            assert_eq!(matched, ["explicit.stat_together"], "{lines:?}");
        }
    }
}

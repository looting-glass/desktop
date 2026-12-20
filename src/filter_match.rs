//! Which of a listed item's mods match the price check's enabled mod filters, for the item pane
//! to mark beside your own roll. A listed mod matches a filter that searches one of the trade
//! stats it's found by (`ListedMod::stats`): "+47 to maximum Life" listed as
//! `explicit.stat_3299347043` matches an enabled filter with that id. Pseudo stats ("+52 total
//! maximum Life") add up several mods, so no one line matches them.

use crate::trade::{Filter, FilterId, ListedItem, ListedMod};

/// The first enabled mod filter that `m` matches, if any.
pub fn matching_filter<'a>(m: &ListedMod, filters: &'a [Filter]) -> Option<&'a Filter> {
    mod_filters(filters).find(|filter| matches(m, filter))
}

/// How many of the enabled stat filters `item` has a matching mod for, and how many there are:
/// "Matches 2 of your 3 mod filters"; empty without any enabled.
pub fn summary(item: &ListedItem, filters: &[Filter]) -> String {
    let enabled = mod_filters(filters).count();
    if enabled == 0 {
        return String::new();
    }
    let matched = mod_filters(filters).filter(|filter| item.mods().any(|m| matches(m, filter))).count();
    let noun = if enabled == 1 { "filter" } else { "filters" };
    format!("Matches {matched} of your {enabled} mod {noun}")
}

/// Whether `filter` searches one of the trade stats `m` is found by.
fn matches(m: &ListedMod, filter: &Filter) -> bool {
    matches!(&filter.id, FilterId::Stat(id) if m.stats.contains(id))
}

/// The enabled mod filters: those on one mod's trade stat, which a listed mod line can match.
fn mod_filters(filters: &[Filter]) -> impl Iterator<Item = &Filter> {
    filters.iter().filter(|filter| filter.enabled && matches!(&filter.id, FilterId::Stat(id) if !id.starts_with("pseudo.")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::mock::fetched_items;
    use crate::trade::Comparison;

    /// The recorded PoE 1 boots: Maelström Road, with +47 to maximum Life and +25% to Fire
    /// Resistance among its mods.
    fn boots() -> ListedItem {
        ListedItem::from_fetch(&fetched_items(Game::Poe1)[0], Game::Poe1)
    }

    fn filter(id: &str, label: &str, enabled: bool, roll: &str) -> Filter {
        Filter {
            id: FilterId::from(id),
            label: label.into(),
            tag: "explicit".into(),
            enabled,
            min: None,
            max: None,
            tier: None,
            range: None,
            roll: (!roll.is_empty()).then(|| roll.into()),
            comparison: Comparison::Range,
            spread: None,
        }
    }

    fn life() -> Filter {
        filter("explicit.stat_3299347043", "+52 to maximum Life", true, "52")
    }

    fn line<'a>(item: &'a ListedItem, text: &str) -> &'a ListedMod {
        item.mods().find(|m| m.text == text).unwrap()
    }

    #[test]
    fn a_mod_matches_the_enabled_filter_on_its_trade_stat() {
        let boots = boots();
        let filters = [life()];
        assert_eq!(matching_filter(line(&boots, "+47 to maximum Life"), &filters), Some(&filters[0]));
        assert_eq!(matching_filter(line(&boots, "+25% to Fire Resistance"), &filters), None);
    }

    #[test]
    fn disabled_and_pseudo_filters_match_nothing() {
        let boots = boots();
        let off = [Filter { enabled: false, ..life() }];
        assert_eq!(matching_filter(line(&boots, "+47 to maximum Life"), &off), None, "not in the search");
        let total = [filter("pseudo.pseudo_total_life", "+52 total maximum Life", true, "")];
        assert_eq!(matching_filter(line(&boots, "+47 to maximum Life"), &total), None, "a total of several mods");
        assert_eq!(summary(&boots, &total), "", "no mod filters on");
    }

    #[test]
    fn a_fractured_mod_listed_among_the_explicit_ones_matches_an_explicit_filter_too() {
        let shoes = ListedItem::from_fetch(&fetched_items(Game::Poe2)[0], Game::Poe2);
        let speed = line(&shoes, "15% increased Movement Speed");
        for id in ["explicit.stat_2250533757", "fractured.stat_2250533757"] {
            let filters = [filter(id, "25% increased Movement Speed", true, "25")];
            assert_eq!(matching_filter(speed, &filters), Some(&filters[0]), "{id}");
        }
    }

    #[test]
    fn two_filters_on_one_mod_both_count() {
        // The fractured movement speed is found by an explicit filter and a fractured one alike.
        let shoes = ListedItem::from_fetch(&fetched_items(Game::Poe2)[0], Game::Poe2);
        let filters =
            ["explicit.stat_2250533757", "fractured.stat_2250533757"].map(|id| filter(id, "25% increased Movement Speed", true, "25"));
        assert_eq!(summary(&shoes, &filters), "Matches 2 of your 2 mod filters");
    }

    #[test]
    fn the_same_stat_of_another_kind_is_another_filter() {
        // A crafted life mod is searched as crafted, not explicit.
        let boots = boots();
        let crafted = [filter("crafted.stat_3299347043", "+51 to maximum Life", true, "51")];
        assert_eq!(matching_filter(line(&boots, "+47 to maximum Life"), &crafted), None);
    }

    #[test]
    fn a_mod_without_a_trade_stat_matches_nothing() {
        let plain = ListedMod { text: "+47 to maximum Life".into(), rank: None, ranges: Vec::new(), stats: Vec::new() };
        assert_eq!(matching_filter(&plain, &[life()]), None);
    }

    #[test]
    fn the_summary_counts_the_enabled_mod_filters_the_item_matches() {
        let boots = boots();
        let cold = filter("explicit.stat_4220027924", "+30% to Cold Resistance", true, "30");
        let chaos = filter("explicit.stat_2923486259", "+20% to Chaos Resistance", true, "20");
        let total = filter("pseudo.pseudo_total_life", "+52 total maximum Life", true, "");
        assert_eq!(summary(&boots, &[life(), cold, chaos, total]), "Matches 2 of your 3 mod filters", "no chaos resistance");
        assert_eq!(summary(&boots, &[life()]), "Matches 1 of your 1 mod filter");
        assert_eq!(summary(&ListedItem::default(), &[life()]), "Matches 0 of your 1 mod filter");
    }
}

//! Finding items as the user types, and listing the pinned ones.

use super::Item;
use crate::config::CurrencyPin;
use serde::Serialize;

/// Whether `name` matches what was typed: every word of `query` starts a word of the name, in
/// any order and case ("div orb" and "orb div" find "Divine Orb", "ex" finds "Exalted Orb").
/// An empty query matches everything.
pub fn matches(name: &str, query: &str) -> bool {
    let words: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
    query.split_whitespace().map(str::to_lowercase).all(|typed| words.iter().any(|w| w.starts_with(&typed)))
}

/// How well a matching name fits what was typed, best first: "exalted orb" is Exalted Orb
/// itself before Exalted Shards and before Originator's Exalted Orb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// The whole name.
    Exact,
    /// The name starts with it.
    Start,
    /// Its words start words of the name.
    Words,
}

fn fit(name: &str, query: &str) -> Option<Fit> {
    if !matches(name, query) {
        return None;
    }
    let (name, query) = (name.to_lowercase(), query.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase());
    Some(if name == query {
        Fit::Exact
    } else if name.starts_with(&query) {
        Fit::Start
    } else {
        Fit::Words
    })
}

/// The first `limit` items matching `query`, best fit first, and within a fit in the order
/// given (most traded first).
pub fn search<'a>(items: &'a [Item], query: &str, limit: usize) -> Vec<&'a Item> {
    let mut found: Vec<(Fit, &Item)> = items.iter().filter_map(|item| Some((fit(&item.name, query)?, item))).collect();
    // Stable, so items keep their order within a fit.
    found.sort_by_key(|(fit, _)| *fit);
    found.into_iter().take(limit).map(|(_, item)| item).collect()
}

/// A pinned trade, with both its items.
#[derive(Debug, Serialize, PartialEq)]
pub struct PinnedTrade<'a> {
    pub have: &'a Item,
    pub want: &'a Item,
}

/// The pinned trades, in the order they were pinned; a trade with an item not traded in this
/// league right now is left out.
pub fn pinned<'a>(items: &'a [Item], pins: &[CurrencyPin]) -> Vec<PinnedTrade<'a>> {
    let find = |id: &str| items.iter().find(|item| item.id == id);
    pins.iter().filter_map(|pin| Some(PinnedTrade { have: find(&pin.have)?, want: find(&pin.want)? })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, name: &str) -> Item {
        Item { id: id.into(), name: name.into(), icon: String::new(), price: String::new(), change: String::new() }
    }

    fn names<'a>(items: &[&'a Item]) -> Vec<&'a str> {
        items.iter().map(|i| i.name.as_str()).collect()
    }

    #[test]
    fn typed_words_start_words_of_the_name() {
        assert!(matches("Divine Orb", "div"));
        assert!(matches("Divine Orb", "orb div"));
        assert!(matches("Divine Orb", "DIVINE"));
        assert!(matches("Omen of Divine Sanctification", "omen div"));
        assert!(!matches("Divine Orb", "vine"), "inside a word");
        assert!(!matches("Divine Orb", "div chaos"), "every word has to match");
    }

    #[test]
    fn an_empty_query_matches_everything() {
        assert!(matches("Chaos Orb", ""));
        assert!(matches("Chaos Orb", "   "));
    }

    #[test]
    fn search_keeps_the_order_and_the_limit() {
        let items = [item("1", "Divine Orb"), item("2", "Chaos Orb"), item("3", "Divine Vessel"), item("4", "Orb of Divinity")];
        assert_eq!(names(&search(&items, "div", 10)), ["Divine Orb", "Divine Vessel", "Orb of Divinity"]);
        assert_eq!(names(&search(&items, "div", 2)), ["Divine Orb", "Divine Vessel"]);
        assert!(search(&items, "mirror", 10).is_empty());
    }

    #[test]
    fn the_name_typed_comes_first_then_names_starting_with_it() {
        // Most valuable first, as the list comes.
        let items = [
            item("1", "Originator's Exalted Orb"),
            item("2", "Exalted Shard"),
            item("3", "Exalted Orb"),
            item("4", "Grand Exalted Orb Fragment"),
        ];
        assert_eq!(names(&search(&items, "exalted orb", 10)), ["Exalted Orb", "Originator's Exalted Orb", "Grand Exalted Orb Fragment"]);
        assert_eq!(names(&search(&items, "Exalted  ", 10)), ["Exalted Shard", "Exalted Orb", "Originator's Exalted Orb", "Grand Exalted Orb Fragment"]);
        assert_eq!(names(&search(&items, "", 2)), ["Originator's Exalted Orb", "Exalted Shard"], "nothing typed: the list's own order");
    }

    #[test]
    fn pins_keep_their_order_and_skip_items_not_traded() {
        let items = [item("div", "Divine Orb"), item("chaos", "Chaos Orb"), item("ex", "Exalted Orb")];
        let pin = |have: &str, want: &str| CurrencyPin { have: have.into(), want: want.into() };
        let pins = [pin("ex", "div"), pin("gone", "div"), pin("chaos", "ex")];
        let shown: Vec<_> = pinned(&items, &pins).iter().map(|p| (p.have.name.as_str(), p.want.name.as_str())).collect();
        assert_eq!(shown, [("Exalted Orb", "Divine Orb"), ("Chaos Orb", "Exalted Orb")]);
    }
}

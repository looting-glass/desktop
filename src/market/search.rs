//! Finding items as the user types, and listing the pinned ones.

use super::Item;

/// Whether `name` matches what was typed: every word of `query` starts a word of the name, in
/// any order and case ("div orb" and "orb div" find "Divine Orb", "ex" finds "Exalted Orb").
/// An empty query matches everything.
pub fn matches(name: &str, query: &str) -> bool {
    let words: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
    query.split_whitespace().map(str::to_lowercase).all(|typed| words.iter().any(|w| w.starts_with(&typed)))
}

/// The first `limit` items matching `query`, in the order given (most traded first).
pub fn search<'a>(items: &'a [Item], query: &str, limit: usize) -> Vec<&'a Item> {
    items.iter().filter(|item| matches(&item.name, query)).take(limit).collect()
}

/// The pinned items, in the order they were pinned; pins for items not traded in this league
/// right now are left out.
pub fn pinned<'a>(items: &'a [Item], pins: &[String]) -> Vec<&'a Item> {
    pins.iter().filter_map(|pin| items.iter().find(|item| &item.id == pin)).collect()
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
    fn pins_keep_their_order_and_skip_items_not_traded() {
        let items = [item("div", "Divine Orb"), item("chaos", "Chaos Orb"), item("ex", "Exalted Orb")];
        let pins = ["ex".to_string(), "gone".to_string(), "div".to_string()];
        assert_eq!(names(&pinned(&items, &pins)), ["Exalted Orb", "Divine Orb"]);
    }
}

//! The trade site's static data for one game (`/data/stats` and `/data/items`), fetched once per
//! run: which trade stats an item's mods are, the base types item names are made of, and the type to
//! search each by.

use super::item_type::ItemType;
use super::stat_scope::StatScope;
use crate::item::template;
use serde::Deserialize;
use serde::de::{DeserializeOwned, Deserializer, IgnoredAny};
use serde_json::Value;
use std::collections::HashMap;

// The replies are read as leniently as the API might change: an entry or group without what's
// needed, or with something else in its place, is left out rather than failing the whole data,
// and a reply that isn't what's expected at all reads as empty.

/// `/data/stats`: the trade stats, in groups ("explicit", "implicit", "pseudo", …).
#[derive(Deserialize, Default)]
struct StatsReply {
    #[serde(default)]
    result: Lenient<Vec<Lenient<StatGroup>>>,
}

#[derive(Deserialize)]
struct StatGroup {
    #[serde(default)]
    id: Lenient<String>,
    #[serde(default)]
    entries: Lenient<Vec<Lenient<StatEntry>>>,
}

#[derive(Deserialize)]
struct StatEntry {
    #[serde(default)]
    id: Lenient<String>,
    /// The mod's text with `#` for the numbers that roll, and a [label](StatScope) after it for
    /// some.
    #[serde(default)]
    text: Lenient<String>,
}

/// `/data/items`: every item, in groups by kind.
#[derive(Deserialize, Default)]
struct ItemsReply {
    #[serde(default)]
    result: Lenient<Vec<Lenient<ItemGroup>>>,
}

#[derive(Deserialize)]
struct ItemGroup {
    #[serde(default)]
    entries: Lenient<Vec<Lenient<ItemEntry>>>,
}

#[derive(Deserialize)]
struct ItemEntry {
    /// Whether the entry has a name: a unique's, which base types don't have.
    #[serde(default, rename = "name", deserialize_with = "present")]
    named: bool,
    #[serde(default, rename = "type")]
    base: Lenient<String>,
    /// The item's name where it's listed under another's type: "Bladefall of Trarthus".
    #[serde(default)]
    text: Lenient<String>,
    /// What tells it apart from the others of its type: "alt_z".
    #[serde(default)]
    disc: Lenient<String>,
}

/// A value read as `T` where it is one, and as nothing where it isn't.
struct Lenient<T>(Option<T>);

impl<T> Default for Lenient<T> {
    fn default() -> Self {
        Lenient(None)
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Lenient<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Lenient(T::deserialize(Value::deserialize(deserializer)?).ok()))
    }
}

impl<T> Lenient<Vec<Lenient<T>>> {
    /// The items that were read, in order.
    fn into_read(self) -> impl Iterator<Item = T> {
        self.0.into_iter().flatten().filter_map(|item| item.0)
    }
}

/// Whether the field is there at all, whatever its value (`null` included).
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    IgnoredAny::deserialize(deserializer).map(|_| true)
}

pub struct GameData {
    /// (stat group, text with `#`) -> [(stat id, which items it's for)]
    stats: HashMap<(String, String), Vec<(String, StatScope)>>,
    /// (stat group, [template]) -> the texts `stats` has with numbers of their own beside the ones
    /// that roll, that read as it: "#% chance to gain Onslaught for 4 seconds on Kill" for "#%
    /// chance to gain Onslaught for # seconds on Kill". An option stat, listed with all its numbers
    /// ("Added Small Passive Skills grant: 12% increased Fire Damage"), has none that roll.
    numbered_texts: HashMap<(String, String), Vec<String>>,
    /// (stat group, [count-free](count_free) text) -> the text `stats` has it under.
    count_free_texts: HashMap<(String, String), String>,
    /// Known base types, longest first (for resolving magic item names).
    bases: Vec<String>,
    /// The types listed under another's: name -> (that type, discriminator).
    listed_as: HashMap<String, (String, String)>,
}

impl GameData {
    /// The data in the replies to `/data/stats` and `/data/items`.
    pub fn from_replies(stats: Value, items: Value) -> GameData {
        let stats = StatsReply::deserialize(stats).unwrap_or_default();
        let items = ItemsReply::deserialize(items).unwrap_or_default();
        let mut by_text: HashMap<(String, String), Vec<(String, StatScope)>> = HashMap::new();
        for group in stats.result.into_read() {
            let group_id = group.id.0.unwrap_or_default();
            for (id, text) in group.entries.into_read().filter_map(|e| Some((e.id.0?, e.text.0?))) {
                let (text, scope) = StatScope::split(&text);
                by_text.entry((group_id.clone(), text.to_string())).or_default().push((id, scope));
            }
        }
        let mut numbered_texts: HashMap<(String, String), Vec<String>> = HashMap::new();
        for (group, text) in by_text.keys().filter(|(_, text)| text.contains('#') && text.contains(|c: char| c.is_ascii_digit())) {
            numbered_texts.entry((group.clone(), template(text))).or_default().push(text.clone());
        }
        let mut count_free_texts: HashMap<(String, String), String> = HashMap::new();
        for (group, text) in by_text.keys() {
            let listed = count_free_texts.entry((group.clone(), count_free(text))).or_insert_with(|| text.clone());
            if listed_first(text, listed) {
                *listed = text.clone();
            }
        }
        let (mut bases, mut listed_as) = (Vec::new(), HashMap::new());
        for entry in items.result.into_read().flat_map(|g| g.entries.into_read()).filter(|e| !e.named) {
            let Some(base) = entry.base.0 else { continue };
            if let (Some(text), Some(disc)) = (entry.text.0, entry.disc.0) {
                listed_as.insert(text, (base.clone(), disc));
            }
            bases.push(base);
        }
        // Longest first, and repeats side by side for `dedup`.
        bases.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        bases.dedup();
        GameData { stats: by_text, numbered_texts, count_free_texts, bases, listed_as }
    }

    /// The trade stats in `group` with the text `text` (numbers as `#`), with which items each is
    /// for.
    pub fn stats(&self, group: &str, text: &str) -> Option<&[(String, StatScope)]> {
        self.stats.get(&(group.to_string(), text.to_string())).map(Vec::as_slice)
    }

    /// The trade stats in `group` whose text reads as `text` for any count: "# additional waves"
    /// finds the stat listed as "an additional wave".
    pub fn stats_for_any_count(&self, group: &str, text: &str) -> Option<&[(String, StatScope)]> {
        let listed = self.count_free_texts.get(&(group.to_string(), count_free(text)))?;
        self.stats(group, listed)
    }

    /// The texts of stats in `group` with numbers of their own, such as "for 4 seconds", that
    /// read as `text` with those numbers as `#` too. Which of them a mod is depends on its numbers.
    pub fn texts_with_numbers(&self, group: &str, text: &str) -> &[String] {
        self.numbered_texts.get(&(group.to_string(), text.to_string())).map_or(&[], Vec::as_slice)
    }

    /// Whether the trade site has a stat with the id `id`.
    pub fn knows(&self, id: &str) -> bool {
        self.stats.values().flatten().any(|(known, _)| known == id)
    }

    /// The texts of every mod an item can show as its own (the explicit and implicit stat
    /// groups), sorted, each once.
    pub fn own_mod_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> =
            self.stats.keys().filter(|(group, _)| group == "explicit" || group == "implicit").map(|(_, text)| text.clone()).collect();
        texts.sort();
        texts.dedup();
        texts
    }

    /// Every base type, longest first, so a magic item's name is matched by the longest base in
    /// it ("Sapphire Ring", not "Ring").
    pub fn bases(&self) -> &[String] {
        &self.bases
    }

    /// The type the trade site searches an item of the type `text` by.
    pub fn item_type(&self, text: &str) -> ItemType {
        match self.listed_as.get(text) {
            Some((kind, discriminator)) => ItemType::listed_as(text, kind, discriminator),
            None => ItemType::named(text),
        }
    }

    pub fn stat_count(&self) -> usize {
        self.stats.len()
    }
}

/// Which of two stats with the same [count-free](count_free) text `count_free_texts` keeps:
/// the one with a count ("Map contains # additional Azmeri Spirit" over "Map contains an
/// additional Azmeri Spirit"), since a mod the exact text didn't find has one. Then the first
/// in text order, so every run keeps the same one.
fn listed_first(text: &str, than: &str) -> bool {
    (!text.contains('#'), text) < (!than.contains('#'), than)
}

/// `text` worded the same for one as for any count. The trade site lists a counted stat for one
/// ("an additional wave", "# use remaining" on its own line), the game writes the count it has
/// ("5 additional waves", "5 uses remaining").
fn count_free(text: &str) -> String {
    let line_stem = |line: &str| {
        let line = line.trim().replace("an additional ", "# additional ");
        line.split(' ').map(|word| word.strip_suffix('s').unwrap_or(word)).collect::<Vec<_>>().join(" ")
    };
    text.lines().map(line_stem).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn stats_are_found_by_group_and_text_and_say_which_items_theyre_for() {
        let data = GameData::from_replies(
            json(
                r##"{"result": [{"id": "explicit", "label": "Explicit", "entries": [
                {"id": "explicit.stat_1", "text": "# to Armour", "type": "explicit"},
                {"id": "explicit.stat_2", "text": "# to Armour (Local)", "type": "explicit"},
                {"id": "explicit.stat_3", "type": "explicit"},
                {"id": 4, "text": "# to Evasion"},
                "not an entry"
            ]}, {"id": null, "entries": null}, 7]}"##,
            ),
            json(r#"{"result": []}"#),
        );
        assert_eq!(
            data.stats("explicit", "# to Armour"),
            Some(&[("explicit.stat_1".to_string(), StatScope::Any), ("explicit.stat_2".to_string(), StatScope::Local)][..])
        );
        assert_eq!(data.stats("implicit", "# to Armour"), None);
        assert!(data.knows("explicit.stat_2"));
        assert!(!data.knows("explicit.stat_3"), "no text to find it by");
    }

    #[test]
    fn stats_with_numbers_of_their_own_are_found_by_the_text_with_those_as_numbers_too() {
        let data = GameData::from_replies(
            json(
                r##"{"result": [{"id": "explicit", "entries": [
                {"id": "explicit.stat_1", "text": "#% chance to gain Onslaught for 4 seconds on Kill"},
                {"id": "explicit.stat_2", "text": "#% chance to gain Onslaught for 3 seconds on Kill"},
                {"id": "explicit.stat_3", "text": "#% increased Attack Speed per 10 Dexterity"},
                {"id": "explicit.stat_4", "text": "# to maximum Life"},
                {"id": "explicit.stat_5|13", "text": "Added Small Passive Skills grant: 12% increased Fire Damage"}
            ]}]}"##,
            ),
            json(r#"{"result": []}"#),
        );
        let mut onslaught = data.texts_with_numbers("explicit", "#% chance to gain Onslaught for # seconds on Kill").to_vec();
        onslaught.sort();
        assert_eq!(onslaught, ["#% chance to gain Onslaught for 3 seconds on Kill", "#% chance to gain Onslaught for 4 seconds on Kill"]);
        assert_eq!(
            data.texts_with_numbers("explicit", "#% increased Attack Speed per # Dexterity"),
            ["#% increased Attack Speed per 10 Dexterity"]
        );
        assert!(data.texts_with_numbers("explicit", "# to maximum Life").is_empty(), "no numbers of its own");
        assert!(
            data.texts_with_numbers("explicit", "Added Small Passive Skills grant: #% increased Fire Damage").is_empty(),
            "an option stat has no numbers that roll"
        );
        assert!(data.texts_with_numbers("implicit", "#% increased Attack Speed per # Dexterity").is_empty());
    }

    #[test]
    fn a_reply_thats_not_what_was_expected_reads_as_empty() {
        let data = GameData::from_replies(json(r#"{"result": "maintenance"}"#), json("[]"));
        assert_eq!((data.stat_count(), data.bases().len()), (0, 0));
    }

    #[test]
    fn an_item_listed_under_anothers_type_is_searched_by_that_type_and_its_discriminator() {
        let items = json(
            r#"{"result": [{"id": "gem", "entries": [
                {"type": "Bladefall"},
                {"type": "Bladefall", "text": "Bladefall of Trarthus", "disc": "alt_z"},
                {"type": "Chain Belt", "text": "Auxium Chain Belt (Legacy)", "name": "Auxium", "disc": "legacy"}
            ]}]}"#,
        );
        let data = GameData::from_replies(json(r#"{"result": []}"#), items);
        assert_eq!(data.item_type("Bladefall of Trarthus"), ItemType::listed_as("Bladefall of Trarthus", "Bladefall", "alt_z"));
        assert_eq!(data.item_type("Bladefall"), ItemType::named("Bladefall"));
        assert_eq!(
            data.item_type("Auxium Chain Belt (Legacy)"),
            ItemType::named("Auxium Chain Belt (Legacy)"),
            "uniques are searched by name"
        );
        assert_eq!(data.bases(), ["Bladefall"], "each base once");
    }

    #[test]
    fn a_base_listed_twice_among_others_of_its_length_is_kept_once() {
        // All four letters: only the order by name puts the two "Ring"s side by side.
        let items = json(r#"{"result": [{"entries": [{"type": "Ring"}, {"type": "Belt"}, {"type": "Ring"}]}]}"#);
        let data = GameData::from_replies(json(r#"{"result": []}"#), items);
        assert_eq!(data.bases(), ["Belt", "Ring"]);
    }

    #[test]
    fn bases_are_the_unnamed_items_longest_first_each_once() {
        let items = json(
            r#"{"result": [
                {"label": "Accessories", "entries": [{"type": "Ring"}, {"type": "Sapphire Ring"}, {"name": "Andvarius", "type": "Gold Ring"}]},
                {"label": "Maps", "entries": [{"type": "Ring"}, {"type": "Map (Tier 1)", "flags": {"unique": false}}, {"text": "No type"}]},
                {"label": "Odd", "entries": [{"name": null, "type": "Named Nothing"}, {"type": 5}]},
                {"label": "Odder"}
            ]}"#,
        );
        let data = GameData::from_replies(json(r#"{"result": []}"#), items);
        assert_eq!(data.bases(), ["Sapphire Ring", "Map (Tier 1)", "Ring"]);
    }
}

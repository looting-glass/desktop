//! What the item pane beside the overlay's listings shows of the open listing, worked out here
//! where `cargo test` reaches it: its header and properties, which the pane reads as JSON, and its
//! mod lines, the rows of the `PaneMods` model (`pane_mods_model.rs`), each marked where it
//! matches one of your enabled filters (`filter_match`).

use crate::filter_match::{self, matching_filter};
use crate::item::{ModKind, Rarity, ranges_text};
use crate::trade::{AffixRank, Filter, ListedItem, Listing, Property, Sockets};
use serde::Serialize;

/// The open listing's item, above its mods.
#[derive(Debug, Serialize)]
pub struct ItemPane<'a> {
    /// Which listing it is: "Listing 3 of 10 · 1 exalted · 9h ago".
    listing: String,
    /// How many of your enabled mod filters the item matches: "Matches 2 of your 3 mod filters";
    /// empty with none enabled.
    filter_matches: String,
    /// The line in the rarity's colour: the item's own name, or its type line where it has none
    /// (a magic item's whole name).
    name: &'a str,
    /// The base under the name ("Wyrmscale Boots"); empty where the name line is the type line.
    base: &'a str,
    name_colour: NameColour,
    /// "Rare · Item level 54".
    rarity_line: String,
    /// The item's art, for the pane's picture; empty for none.
    icon: &'a str,
    /// The properties with a value, which the pane shows as tiles: "Armour" at "119".
    tiles: Vec<&'a Property>,
    /// The properties without one, which read as lines: "Boots", "Grants Herald of Ice skill".
    lines: Vec<&'a str>,
    requirements: &'a str,
    sockets: &'a Sockets,
    /// What the sockets come to: "4 sockets · 4-link", "1 of 2 filled"; empty for none.
    sockets_summary: String,
    /// What sets the item apart, its states then its influences: "Corrupted", "Shaper".
    marks: Vec<Mark<'a>>,
}

/// Which of the theme's colours the item's name takes, as near the game's colour for its rarity
/// as a theme has one: the game's yellow and orange for rare and unique items, its blue for magic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum NameColour {
    Caution,
    Accent,
    Text,
}

impl From<Rarity> for NameColour {
    fn from(rarity: Rarity) -> NameColour {
        match rarity {
            Rarity::Rare | Rarity::Unique => NameColour::Caution,
            Rarity::Magic => NameColour::Accent,
            Rarity::Normal | Rarity::Currency | Rarity::Gem | Rarity::DivinationCard | Rarity::Other => NameColour::Text,
        }
    }
}

/// One of the item's marks, a chip under its name.
#[derive(Debug, PartialEq, Serialize)]
struct Mark<'a> {
    text: &'a str,
    /// In the danger colour: corruption can't be undone.
    warn: bool,
}

impl<'a> ItemPane<'a> {
    /// The pane of `listing`, which is row `row` of `count` listings, for a search with `filters`.
    pub fn new(listing: &'a Listing, row: usize, count: usize, filters: &[Filter]) -> ItemPane<'a> {
        let item = &listing.item;
        let position = format!("Listing {} of {count}", row + 1);
        let age = if listing.age.is_empty() { String::new() } else { format!("{} ago", listing.age) };
        let (name, base) = if item.name.is_empty() { (&item.type_line, "") } else { (&item.name, item.type_line.as_str()) };
        let level = item.item_level.map(|level| format!("Item level {level}")).unwrap_or_default();
        let states = [
            (item.corrupted, Mark { text: "Corrupted", warn: true }),
            (item.mirrored, Mark { text: "Mirrored", warn: false }),
            (!item.identified, Mark { text: "Unidentified", warn: false }),
        ];
        let marks = states
            .into_iter()
            .filter_map(|(on, mark)| on.then_some(mark))
            .chain(item.influences.iter().map(|influence| Mark { text: influence, warn: false }));
        ItemPane {
            listing: joined(&[&position, &listing.price, &age]),
            filter_matches: filter_match::summary(item, filters),
            name,
            base,
            name_colour: item.rarity.into(),
            rarity_line: joined(&[item.rarity.name(), &level]),
            icon: &item.icon,
            tiles: item.properties.iter().filter(|p| !p.value.is_empty()).collect(),
            lines: item.properties.iter().filter(|p| p.value.is_empty()).map(|p| p.name.as_str()).collect(),
            requirements: &item.requirements,
            sockets: &item.sockets,
            sockets_summary: item.sockets.summary(),
            marks: marks.collect(),
        }
    }
}

/// The parts that aren't empty, between dots: "Listing 3 of 10 · 9h ago".
fn joined(parts: &[&str]) -> String {
    parts.iter().copied().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// One mod line of the pane, under its kind's heading.
#[derive(Debug, Clone, PartialEq)]
pub struct PaneMod {
    pub kind: ModKind,
    /// The line opens its kind's group, so it draws the heading.
    pub first_of_kind: bool,
    pub text: String,
    /// The affix's rank as its tag reads, "P6" for a prefix of rank 6; empty for mods without one.
    pub rank: String,
    /// Of the best rank, which the tag shows off.
    pub top_rank: bool,
    /// What the rank can roll ("40–54"), empty for none.
    pub range: String,
    /// Matches one of your enabled filters, so the pane marks it.
    pub matched: bool,
    /// Your roll on the filter it matches ("52"), empty where it matches none or the filter has
    /// no roll.
    pub your_roll: String,
}

/// The lines of `item`'s mods, group by group in the tooltip's order, against a search's
/// `filters`.
pub fn mod_lines(item: &ListedItem, filters: &[Filter]) -> Vec<PaneMod> {
    item.mod_groups
        .iter()
        .flat_map(|group| {
            group.mods.iter().enumerate().map(|(i, m)| {
                let filter = matching_filter(m, filters);
                PaneMod {
                    kind: group.kind,
                    first_of_kind: i == 0,
                    text: m.text.clone(),
                    rank: m.rank.map(AffixRank::code).unwrap_or_default(),
                    top_rank: m.rank.is_some_and(|r| r.rank == 1),
                    range: ranges_text(&m.ranges),
                    matched: filter.is_some(),
                    your_roll: filter.and_then(|f| f.roll.clone()).unwrap_or_default(),
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::mock::fetched_items;
    use crate::trade::Comparison;
    use serde_json::json;

    /// The recorded item named `name` from a search in `game`.
    fn recorded_item(game: Game, name: &str) -> ListedItem {
        ListedItem::from_fetch(fetched_items(game).iter().find(|item| item["name"] == name).unwrap(), game)
    }

    fn for_sale(item: ListedItem) -> Listing {
        Listing { price: "1 divine".into(), seller: "Seller".into(), age: "9h".into(), item, stale: false, asking: None }
    }

    fn kaoms_heart() -> Listing {
        for_sale(recorded_item(Game::Poe1, "Kaom's Heart"))
    }

    fn pane_json(pane: &ItemPane) -> serde_json::Value {
        serde_json::to_value(pane).unwrap()
    }

    #[test]
    fn the_header_says_which_listing_it_is() {
        let listing = kaoms_heart();
        assert_eq!(pane_json(&ItemPane::new(&listing, 2, 10, &[]))["listing"], "Listing 3 of 10 · 1 divine · 9h ago");
        let unpriced = Listing { price: String::new(), ..kaoms_heart() };
        assert_eq!(pane_json(&ItemPane::new(&unpriced, 0, 1, &[]))["listing"], "Listing 1 of 1 · 9h ago");
        let undated = Listing { age: String::new(), ..kaoms_heart() };
        assert_eq!(pane_json(&ItemPane::new(&undated, 0, 1, &[]))["listing"], "Listing 1 of 1 · 1 divine", "no \"ago\" on the price");
    }

    #[test]
    fn the_pane_reads_the_listed_item() {
        let listing = kaoms_heart();
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[]));
        assert_eq!(
            (&pane["name"], &pane["base"], &pane["name_colour"], &pane["rarity_line"]),
            (&"Kaom's Heart".into(), &"Glorious Plate".into(), &"caution".into(), &"Unique · Item level 80".into())
        );
        assert_eq!(pane["tiles"][0], json!({ "name": "Armour", "value": "862", "augmented": false }));
        assert_eq!(pane["requirements"], "Level 68, 191 Str");
        assert_eq!((&pane["sockets"], &pane["sockets_summary"]), (&json!({ "kind": "none" }), &"".into()));
        assert_eq!(pane["marks"], json!([]));
    }

    #[test]
    fn properties_without_a_value_read_as_lines_apart_from_the_tiles() {
        let listing = for_sale(recorded_item(Game::Poe2, "Foe Trail"));
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[]));
        assert_eq!(pane["lines"], json!(["Boots"]), "the item class has no value");
        let tiles: Vec<&serde_json::Value> = pane["tiles"].as_array().unwrap().iter().map(|tile| &tile["name"]).collect();
        assert_eq!(tiles, ["Evasion Rating", "Energy Shield"]);
    }

    #[test]
    fn an_item_without_a_name_of_its_own_shows_its_type_line_in_the_rarity_colour() {
        let ring = ListedItem { type_line: "Sapphire Ring of the Seal".into(), rarity: Rarity::Magic, ..ListedItem::default() };
        let listing = for_sale(ring);
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[]));
        assert_eq!(
            (&pane["name"], &pane["base"], &pane["name_colour"], &pane["rarity_line"]),
            (&"Sapphire Ring of the Seal".into(), &"".into(), &"accent".into(), &"Magic".into()),
            "no item level in the reply"
        );
        let gem = ListedItem { type_line: "Fireball".into(), rarity: Rarity::Gem, ..ListedItem::default() };
        assert_eq!(pane_json(&ItemPane::new(&for_sale(gem), 0, 1, &[]))["name_colour"], "text");
    }

    #[test]
    fn the_marks_are_the_states_then_the_influences_with_corruption_a_warning() {
        let item = ListedItem {
            corrupted: true,
            mirrored: true,
            identified: false,
            influences: vec!["Hunter".into(), "Shaper".into()],
            ..ListedItem::default()
        };
        let listing = for_sale(item);
        assert_eq!(
            pane_json(&ItemPane::new(&listing, 0, 1, &[]))["marks"],
            json!([
                { "text": "Corrupted", "warn": true }, { "text": "Mirrored", "warn": false },
                { "text": "Unidentified", "warn": false }, { "text": "Hunter", "warn": false }, { "text": "Shaper", "warn": false },
            ])
        );
    }

    #[test]
    fn the_pane_reads_each_games_sockets_as_its_own() {
        let listing = for_sale(recorded_item(Game::Poe2, "Foe Trail"));
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[]));
        assert_eq!((&pane["sockets"]["kind"], &pane["sockets"]["slots"][0]["name"]), (&"augment".into(), &"Lesser Desert Rune".into()));
        assert_eq!(pane["sockets_summary"], "1 of 1 filled");
        let listing = for_sale(recorded_item(Game::Poe1, "Maelström Road"));
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[]));
        let white = |row, column, link| json!({ "colour": { "name": "White socket", "fill": "#e6e6e6" }, "row": row, "column": column, "link": link });
        assert_eq!(
            pane["sockets"],
            json!({ "kind": "linked", "columns": 2, "link_fill": "#c8a060", "sockets": [
                white(0, 0, serde_json::Value::Null), white(0, 1, "left".into()), white(1, 1, "up".into()), white(1, 0, "right".into()),
            ] }),
            "four linked sockets on a 2-wide pair of boots, zigzagging as the game draws them"
        );
        assert_eq!(pane["sockets_summary"], "4 sockets · 4-link");
    }

    #[test]
    fn each_kind_of_mod_opens_its_own_group() {
        let lines = mod_lines(&recorded_item(Game::Poe2, "Foe Trail"), &[]);
        let openers: Vec<(ModKind, &str)> = lines.iter().filter(|l| l.first_of_kind).map(|l| (l.kind, l.text.as_str())).collect();
        assert_eq!(
            openers,
            [
                (ModKind::Rune, "+10% to Fire Resistance"),
                (ModKind::Fractured, "15% increased Movement Speed"),
                (ModKind::Explicit, "+35 to maximum Life"),
                (ModKind::Desecrated, "+54 to Evasion Rating"),
            ]
        );
        assert_eq!(lines.len(), 3 + 1 + 4 + 2);
    }

    #[test]
    fn affixes_carry_their_rank_and_what_it_rolls() {
        let lines = mod_lines(&recorded_item(Game::Poe2, "Foe Trail"), &[]);
        let tags: Vec<(&str, &str)> = lines.iter().map(|l| (l.rank.as_str(), l.range.as_str())).collect();
        assert_eq!(&tags[..3], [("", ""); 3], "rune mods have no rank");
        assert_eq!(tags[3], ("P5", "15"), "15% movement speed only rolls 15");
        assert_eq!(tags[4], ("P7", "30–39"));
        assert_eq!(tags[5], ("S7", "11–15"));
        assert!(lines.iter().all(|l| !l.top_rank), "no rank 1 on these boots");
    }

    #[test]
    fn a_rank_1_affix_is_the_top_rank() {
        let item = json!({ "explicitMods": [
            { "description": "+30% to Fire Resistance", "mods": [{ "tier": "S1", "magnitudes": [{ "min": "29", "max": "32" }] }] },
        ] });
        let line = &mod_lines(&ListedItem::from_fetch(&item, Game::Poe1), &[])[0];
        assert_eq!((line.rank.as_str(), line.top_rank, line.range.as_str()), ("S1", true, "29–32"));
    }

    fn life_filter() -> Filter {
        Filter {
            id: "explicit.stat_3299347043".into(),
            label: "+52 to maximum Life".into(),
            tag: "explicit".into(),
            enabled: true,
            min: Some(47.0),
            max: None,
            tier: None,
            range: None,
            roll: Some("52".into()),
            comparison: Comparison::Range,
            spread: None,
        }
    }

    #[test]
    fn a_mod_your_filters_search_for_is_marked_with_your_roll() {
        let lines = mod_lines(&recorded_item(Game::Poe1, "Maelström Road"), &[life_filter()]);
        let marked: Vec<(&str, &str)> = lines.iter().filter(|l| l.matched).map(|l| (l.text.as_str(), l.your_roll.as_str())).collect();
        assert_eq!(marked, [("+47 to maximum Life", "52")]);
        assert!(lines.iter().filter(|l| !l.matched).all(|l| l.your_roll.is_empty()));
    }

    #[test]
    fn the_header_says_how_many_of_your_filters_the_item_matches() {
        let listing = for_sale(recorded_item(Game::Poe1, "Maelström Road"));
        let chaos = Filter { id: "explicit.stat_2923486259".into(), roll: Some("20".into()), ..life_filter() };
        let pane = pane_json(&ItemPane::new(&listing, 0, 1, &[life_filter(), chaos]));
        assert_eq!(pane["filter_matches"], "Matches 1 of your 2 mod filters");
        assert_eq!(pane_json(&ItemPane::new(&listing, 0, 1, &[]))["filter_matches"], "", "no filters on, nothing to say");
    }

    #[test]
    fn an_item_without_mods_has_no_lines() {
        assert_eq!(mod_lines(&ListedItem::default(), &[]), []);
    }
}

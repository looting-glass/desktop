//! What the item pane beside the overlay's listings shows of the open listing, worked out here
//! where `cargo test` reaches it: its header and properties, which the pane reads as JSON, and its
//! mod lines, the rows of the `PaneMods` model (`pane_mods_model.rs`).

use crate::item::{ModKind, ranges_text};
use crate::trade::{AffixRank, ListedItem, Listing, Property, Sockets};
use serde::Serialize;

/// The open listing's item, above its mods.
#[derive(Debug, Serialize)]
pub struct ItemPane<'a> {
    /// Which listing it is: "Listing 3 of 10 · 1 exalted · 9h ago".
    listing: String,
    name: &'a str,
    type_line: &'a str,
    /// As the game names it ("Rare").
    rarity: &'static str,
    /// The item's art, for the pane's picture; empty for none.
    icon: &'a str,
    item_level: Option<u64>,
    properties: &'a [Property],
    requirements: &'a str,
    sockets: &'a Sockets,
    /// What the sockets come to: "4 sockets · 4-link", "1 of 2 filled"; empty for none.
    sockets_summary: String,
    influences: &'a [String],
    corrupted: bool,
    mirrored: bool,
    unidentified: bool,
}

impl<'a> ItemPane<'a> {
    /// The pane of `listing`, which is row `row` of `count` listings.
    pub fn new(listing: &'a Listing, row: usize, count: usize) -> ItemPane<'a> {
        let item = &listing.item;
        let mut which = vec![format!("Listing {} of {count}", row + 1)];
        if !listing.price.is_empty() {
            which.push(listing.price.clone());
        }
        if !listing.age.is_empty() {
            which.push(format!("{} ago", listing.age));
        }
        ItemPane {
            listing: which.join(" · "),
            name: &item.name,
            type_line: &item.type_line,
            rarity: item.rarity.name(),
            icon: &item.icon,
            item_level: item.item_level,
            properties: &item.properties,
            requirements: &item.requirements,
            sockets: &item.sockets,
            sockets_summary: item.sockets.summary(),
            influences: &item.influences,
            corrupted: item.corrupted,
            mirrored: item.mirrored,
            unidentified: !item.identified,
        }
    }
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
}

/// The lines of `item`'s mods, group by group in the tooltip's order.
pub fn mod_lines(item: &ListedItem) -> Vec<PaneMod> {
    item.mod_groups
        .iter()
        .flat_map(|group| {
            group.mods.iter().enumerate().map(|(i, m)| PaneMod {
                kind: group.kind,
                first_of_kind: i == 0,
                text: m.text.clone(),
                rank: m.rank.map(AffixRank::code).unwrap_or_default(),
                top_rank: m.rank.is_some_and(|r| r.rank == 1),
                range: ranges_text(&m.ranges),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::trade::parse_listed_item;

    fn kaoms_heart() -> Listing {
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe1-unique.json")).unwrap();
        Listing {
            price: "1 divine".into(),
            seller: "Seller".into(),
            age: "9h".into(),
            item: parse_listed_item(&items[0], Game::Poe1),
            stale: false,
            asking: None,
        }
    }

    fn json(pane: &ItemPane) -> serde_json::Value {
        serde_json::to_value(pane).unwrap()
    }

    #[test]
    fn the_header_says_which_listing_it_is() {
        let listing = kaoms_heart();
        assert_eq!(json(&ItemPane::new(&listing, 2, 10))["listing"], "Listing 3 of 10 · 1 divine · 9h ago");
        let unpriced = Listing { price: String::new(), ..kaoms_heart() };
        assert_eq!(json(&ItemPane::new(&unpriced, 0, 1))["listing"], "Listing 1 of 1 · 9h ago");
        let undated = Listing { age: String::new(), ..kaoms_heart() };
        assert_eq!(json(&ItemPane::new(&undated, 0, 1))["listing"], "Listing 1 of 1 · 1 divine", "no \"ago\" on the price");
    }

    #[test]
    fn the_pane_reads_the_listed_item() {
        let listing = kaoms_heart();
        let pane = json(&ItemPane::new(&listing, 0, 1));
        assert_eq!(
            (&pane["name"], &pane["type_line"], &pane["rarity"]),
            (&"Kaom's Heart".into(), &"Glorious Plate".into(), &"Unique".into())
        );
        assert_eq!(pane["properties"][0], serde_json::json!({ "name": "Armour", "value": "862", "augmented": false }));
        assert_eq!(pane["requirements"], "Level 68, 191 Str");
        assert_eq!((&pane["sockets"], &pane["sockets_summary"]), (&serde_json::json!({ "kind": "none" }), &"".into()));
        assert_eq!((&pane["corrupted"], &pane["mirrored"], &pane["unidentified"]), (&false.into(), &false.into(), &false.into()));
    }

    #[test]
    fn the_pane_reads_each_games_sockets_as_its_own() {
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe2-rare-boots.json")).unwrap();
        let listing = Listing { item: parse_listed_item(&items[0], Game::Poe2), ..kaoms_heart() };
        let pane = json(&ItemPane::new(&listing, 0, 1));
        assert_eq!((&pane["sockets"]["kind"], &pane["sockets"]["slots"][0]["name"]), (&"augment".into(), &"Lesser Desert Rune".into()));
        assert_eq!(pane["sockets_summary"], "1 of 1 filled");
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe1-rare-boots.json")).unwrap();
        let listing = Listing { item: parse_listed_item(&items[0], Game::Poe1), ..kaoms_heart() };
        let pane = json(&ItemPane::new(&listing, 0, 1));
        let white = |row, column, link| serde_json::json!({ "colour": "W", "row": row, "column": column, "link": link });
        assert_eq!(
            pane["sockets"],
            serde_json::json!({ "kind": "linked", "columns": 2, "sockets": [
                white(0, 0, serde_json::Value::Null), white(0, 1, "left".into()), white(1, 1, "up".into()), white(1, 0, "right".into()),
            ] }),
            "four linked sockets on a 2-wide pair of boots, zigzagging as the game draws them"
        );
        assert_eq!(pane["sockets_summary"], "4 sockets · 4-link");
    }

    #[test]
    fn each_kind_of_mod_opens_its_own_group() {
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe2-rare-boots.json")).unwrap();
        let lines = mod_lines(&parse_listed_item(&items[0], Game::Poe2));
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
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe2-rare-boots.json")).unwrap();
        let lines = mod_lines(&parse_listed_item(&items[0], Game::Poe2));
        let tags: Vec<(&str, &str)> = lines.iter().map(|l| (l.rank.as_str(), l.range.as_str())).collect();
        assert_eq!(&tags[..3], [("", ""); 3], "rune mods have no rank");
        assert_eq!(tags[3], ("P5", "15"), "15% movement speed only rolls 15");
        assert_eq!(tags[4], ("P7", "30–39"));
        assert_eq!(tags[5], ("S7", "11–15"));
        assert!(lines.iter().all(|l| !l.top_rank), "no rank 1 on these boots");
    }

    #[test]
    fn a_rank_1_affix_is_the_top_rank() {
        let item: serde_json::Value = serde_json::json!({ "explicitMods": [
            { "description": "+30% to Fire Resistance", "mods": [{ "tier": "S1", "magnitudes": [{ "min": "29", "max": "32" }] }] },
        ] });
        let line = &mod_lines(&parse_listed_item(&item, Game::Poe1))[0];
        assert_eq!((line.rank.as_str(), line.top_rank, line.range.as_str()), ("S1", true, "29–32"));
    }

    #[test]
    fn an_item_without_mods_has_no_lines() {
        assert_eq!(mod_lines(&ListedItem::default()), []);
    }
}

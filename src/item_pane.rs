//! What the item pane beside the overlay's listings shows of the open listing, worked out here
//! where `cargo test` reaches it: its header and properties, which the pane reads as JSON, and its
//! mod lines, the rows of the `PaneMods` model (`pane_mods_model.rs`).

use crate::item::ModKind;
use crate::trade::{ListedItem, Listing, Property};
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
    item_level: Option<u64>,
    properties: &'a [Property],
    requirements: &'a str,
    sockets: &'a str,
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
            item_level: item.item_level,
            properties: &item.properties,
            requirements: &item.requirements,
            sockets: &item.sockets,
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
}

/// The lines of `item`'s mods, group by group in the tooltip's order.
pub fn mod_lines(item: &ListedItem) -> Vec<PaneMod> {
    item.mod_groups
        .iter()
        .flat_map(|group| {
            group.mods.iter().enumerate().map(|(i, m)| PaneMod { kind: group.kind, first_of_kind: i == 0, text: m.text.clone() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade::parse_listed_item;

    fn kaoms_heart() -> Listing {
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe1-unique.json")).unwrap();
        Listing {
            price: "1 divine".into(),
            seller: "Seller".into(),
            age: "9h".into(),
            item: parse_listed_item(&items[0]),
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
        assert_eq!(pane["properties"][0], serde_json::json!({ "text": "Armour: 862", "augmented": false }));
        assert_eq!(pane["requirements"], "Level 68, 191 Str");
        assert_eq!((&pane["corrupted"], &pane["mirrored"], &pane["unidentified"]), (&false.into(), &false.into(), &false.into()));
    }

    #[test]
    fn each_kind_of_mod_opens_its_own_group() {
        let items: Vec<serde_json::Value> = serde_json::from_str(include_str!("../dev/fetch/poe2-rare-boots.json")).unwrap();
        let lines = mod_lines(&parse_listed_item(&items[0]));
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
    fn an_item_without_mods_has_no_lines() {
        assert_eq!(mod_lines(&ListedItem::default()), []);
    }
}

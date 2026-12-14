//! The item a listing sells, from its fetch reply (`/api/trade*/fetch/…`, each result's `item`),
//! kept as the listing's item pane shows it: its name, properties, requirements, sockets and mods
//! by kind, and nothing else of the reply. A field that's missing or not as expected leaves that
//! part out; it never fails the price check.
//!
//! The fields are GGG's item format (their API reference, *Item*), except the mods: a fetch gives
//! each as an object with its text, its `domain` (the kind, which can differ from the array it's
//! in: a fractured mod is among the explicit ones) and, for an affix, its tier and roll ranges.

use crate::item::{ModKind, Rarity, roll_range, without_markup};
use serde::Serialize;
use serde_json::Value;

/// A listed item, as its pane shows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListedItem {
    /// "Maelström Road"; empty where the item has no name of its own (normal and magic items).
    pub name: String,
    /// "Wyrmscale Boots", or a magic item's whole name.
    pub type_line: String,
    /// `Other` where the reply names none or one the app doesn't know.
    pub rarity: Rarity,
    /// `None` where the reply has none.
    pub item_level: Option<u64>,
    /// The tooltip's property lines: "Quality: +20%", "Armour: 119".
    pub properties: Vec<Property>,
    /// "Level 51, 48 Str, 48 Dex", or empty for none.
    pub requirements: String,
    /// "R-G-B W" (PoE 1, linked with `-`), "S S" (PoE 2's rune sockets), or empty for none.
    pub sockets: String,
    /// The mods by kind, in the order the tooltip lists them (`ModKind::ALL`).
    pub mod_groups: Vec<ModGroup>,
    pub corrupted: bool,
    /// A Mirror of Kalandra's copy, which the reply calls `duplicated`.
    pub mirrored: bool,
    /// False only where the reply says so: most replies leave the field out for identified items.
    pub identified: bool,
    /// PoE 1 influences, as the game names them: "Shaper", "Hunter".
    pub influences: Vec<String>,
}

/// One property line of a listed item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Property {
    /// "Quality: +20%", without PoE 2's keyword markup.
    pub text: String,
    /// Raised by the item's own mods or quality: the game shows these values in blue.
    pub augmented: bool,
}

/// The mods of one kind on a listed item.
#[derive(Debug, Clone, PartialEq)]
pub struct ModGroup {
    pub kind: ModKind,
    /// Never empty: a kind the item has no mods of gets no group.
    pub mods: Vec<ListedMod>,
}

/// One mod line of a listed item.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedMod {
    /// "+47 to maximum Life", without PoE 2's keyword markup.
    pub text: String,
    /// An affix's tier, 1 the best; `None` for mods without tiers (uniques', crafted mods' ranks).
    /// A line made of two affixes keeps the first one's tier and ranges; every recorded line has
    /// one affix.
    pub tier: Option<u32>,
    /// The range each value of an affix can roll in, low to high as the filter rows show them.
    /// Left empty for mods without a tier, whose numbers aren't rolls: Kaom's Heart's +500 life
    /// reads 1000–1000.
    pub ranges: Vec<(f64, f64)>,
}

/// The listed item of a fetch result's `item`.
pub fn parse(item: &Value) -> ListedItem {
    ListedItem {
        name: text(&item["name"]),
        type_line: text(&item["typeLine"]),
        rarity: Rarity::from_name(item["rarity"].as_str().unwrap_or_default()),
        item_level: item["ilvl"].as_u64(),
        properties: array(&item["properties"]).filter_map(property).collect(),
        requirements: array(&item["requirements"]).filter_map(requirement).collect::<Vec<_>>().join(", "),
        sockets: sockets(&item["sockets"]),
        mod_groups: mod_groups(item),
        corrupted: item["corrupted"].as_bool().unwrap_or(false),
        mirrored: item["duplicated"].as_bool().unwrap_or(false),
        identified: item["identified"].as_bool().unwrap_or(true),
        influences: influences(&item["influences"]),
    }
}

fn array(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn text(v: &Value) -> String {
    without_markup(v.as_str().unwrap_or_default()).into_owned()
}

/// A property line: "Quality: +20%" (`displayMode` 0), a template's values filled in (3), or the
/// name alone where it has no values ("Boots").
fn property(p: &Value) -> Option<Property> {
    // Each value is [text, display type]; display type 1 is a value the item's mods raised.
    let augmented = array(&p["values"]).any(|v| v[1].as_u64() == Some(1));
    Some(Property { text: line(p, ": ")?, augmented })
}

/// A requirement: "Level 51" (`displayMode` 0) or "48 Str" (1).
fn requirement(r: &Value) -> Option<String> {
    line(r, " ")
}

/// A property or requirement as the tooltip writes it, `separator` between name and values.
fn line(p: &Value, separator: &str) -> Option<String> {
    let name = text(&p["name"]);
    let values: Vec<String> = array(&p["values"]).map(|v| text(&v[0])).collect();
    if name.is_empty() {
        return None;
    }
    if values.is_empty() {
        return Some(name);
    }
    Some(match p["displayMode"].as_u64() {
        Some(1) => format!("{} {name}", values.join(", ")),
        Some(3) => values.iter().enumerate().fold(name, |line, (i, value)| line.replace(&format!("{{{i}}}"), value)),
        _ => format!("{name}{separator}{}", values.join(", ")),
    })
}

/// "R-G-B W": PoE 1 sockets by colour, linked with `-` within a group. PoE 2's sockets have no
/// colour and no links (each reply gives them group 0 all the same), so each is an "S" apart,
/// as the game's own item text writes them.
fn sockets(sockets: &Value) -> String {
    let mut line = String::new();
    let mut group = None;
    for socket in array(sockets) {
        if !line.is_empty() {
            let linked = socket["sColour"].is_string() && socket["group"].as_u64() == group;
            line.push(if linked { '-' } else { ' ' });
        }
        group = socket["group"].as_u64();
        line.push_str(socket["sColour"].as_str().unwrap_or("S"));
    }
    line
}

/// The item's mods by kind, in the tooltip's order (`ModKind::ALL`): each under the kind its
/// `domain` names, or else the kind of the array it's in (`explicitMods` and the like).
fn mod_groups(item: &Value) -> Vec<ModGroup> {
    let mut groups: Vec<ModGroup> = ModKind::ALL.into_iter().map(|kind| ModGroup { kind, mods: Vec::new() }).collect();
    for in_array in ModKind::ALL {
        for m in array(&item[format!("{}Mods", in_array.name())]) {
            let kind = m["domain"].as_str().and_then(|domain| domain.parse().ok()).unwrap_or(in_array);
            if let (Some(group), Some(listed)) = (groups.iter_mut().find(|g| g.kind == kind), listed_mod(m)) {
                group.mods.push(listed);
            }
        }
    }
    groups.retain(|group| !group.mods.is_empty());
    groups
}

/// A mod given as an object with its `description` and the affixes behind it, or as plain text.
fn listed_mod(m: &Value) -> Option<ListedMod> {
    let line = match m.as_str() {
        Some(plain) => without_markup(plain).into_owned(),
        None => text(&m["description"]),
    };
    if line.is_empty() {
        return None;
    }
    let affix = array(&m["mods"]).find_map(|a| Some((tier(a["tier"].as_str()?)?, a)));
    let ranges = affix
        .map(|(_, a)| {
            array(&a["magnitudes"])
                .filter_map(|r| Some(roll_range(r["min"].as_str()?.parse().ok()?, r["max"].as_str()?.parse().ok()?)))
                .collect()
        })
        .unwrap_or_default();
    Some(ListedMod { text: line, tier: affix.map(|(tier, _)| tier), ranges })
}

/// The tier of a prefix ("P6") or suffix ("S5"); a crafted mod's rank ("R3") isn't one.
fn tier(code: &str) -> Option<u32> {
    code.strip_prefix(['P', 'S'])?.parse().ok()
}

/// "Shaper", "Hunter": the influences set on the item, named as the game does.
fn influences(influences: &Value) -> Vec<String> {
    let mut names: Vec<String> = influences
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, on)| on.as_bool() == Some(true))
        .map(|(name, _)| title_case(name))
        .collect();
    names.sort();
    names
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn recorded(file: &str) -> Vec<ListedItem> {
        let items: Vec<Value> = serde_json::from_str(file).unwrap();
        items.iter().map(parse).collect()
    }

    fn poe1_boots() -> Vec<ListedItem> {
        recorded(include_str!("../../dev/fetch/poe1-rare-boots.json"))
    }

    fn poe2_boots() -> Vec<ListedItem> {
        recorded(include_str!("../../dev/fetch/poe2-rare-boots.json"))
    }

    fn texts(group: &ModGroup) -> Vec<&str> {
        group.mods.iter().map(|m| m.text.as_str()).collect()
    }

    fn kinds(item: &ListedItem) -> Vec<ModKind> {
        item.mod_groups.iter().map(|g| g.kind).collect()
    }

    #[test]
    fn a_poe1_rare_reads_like_its_tooltip() {
        // As the game copies it: Quality: +20% (augmented), Armour: 119 (augmented), …
        let boots = &poe1_boots()[0];
        assert_eq!((boots.name.as_str(), boots.type_line.as_str()), ("Maelström Road", "Wyrmscale Boots"));
        assert_eq!((boots.rarity, boots.item_level), (Rarity::Rare, Some(54)));
        let properties: Vec<(&str, bool)> = boots.properties.iter().map(|p| (p.text.as_str(), p.augmented)).collect();
        assert_eq!(properties, [("Quality: +20%", true), ("Armour: 119", true), ("Evasion Rating: 119", true)]);
        assert_eq!(boots.requirements, "Level 51, 48 Str, 48 Dex");
        assert_eq!(boots.sockets, "W-W-W-W");
        assert_eq!(kinds(boots), [ModKind::Explicit]);
        assert_eq!(texts(&boots.mod_groups[0])[..2], ["7% increased Armour and Evasion", "+47 to maximum Life"]);
        assert!(!boots.corrupted && !boots.mirrored && boots.identified && boots.influences.is_empty());
    }

    #[test]
    fn affixes_keep_their_tier_and_roll_ranges() {
        let life = &poe1_boots()[0].mod_groups[0].mods[1];
        assert_eq!((life.tier, life.ranges.as_slice()), (Some(6), [(40.0, 54.0)].as_slice()), "Stalwart, P6");
        let lightning = &poe1_boots()[0].mod_groups[0].mods[4];
        assert_eq!((lightning.tier, lightning.ranges.as_slice()), (Some(8), [(6.0, 11.0)].as_slice()), "of the Cloud, S8");
    }

    #[test]
    fn crafted_mods_are_a_group_of_their_own_with_a_rank_but_no_tier() {
        let boots = &poe1_boots()[6];
        assert_eq!(kinds(boots), [ModKind::Explicit, ModKind::Crafted]);
        let crafted = &boots.mod_groups[1].mods[0];
        assert_eq!((crafted.text.as_str(), crafted.tier), ("+51 to maximum Life", None), "R3 is a rank");
        assert!(crafted.ranges.is_empty());
        assert_eq!(poe1_boots()[8].sockets, "W-W W", "two linked and one apart");
    }

    #[test]
    fn a_poe2_rare_has_its_rune_fractured_and_desecrated_mods_apart() {
        let shoes = &poe2_boots()[0];
        assert_eq!((shoes.name.as_str(), shoes.type_line.as_str()), ("Foe Trail", "Hunting Shoes"));
        assert_eq!(kinds(shoes), [ModKind::Rune, ModKind::Fractured, ModKind::Explicit, ModKind::Desecrated]);
        assert_eq!(texts(&shoes.mod_groups[0])[0], "+10% to Fire Resistance", "without PoE 2's keyword markup");
        assert_eq!(texts(&shoes.mod_groups[1]), ["15% increased Movement Speed"], "among the explicit mods in the reply");
        assert_eq!(texts(&shoes.mod_groups[3]), ["+54 to Evasion Rating", "+16 to maximum Energy Shield"]);
        assert_eq!(shoes.sockets, "S", "one rune socket");
        let properties: Vec<&str> = shoes.properties.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(properties, ["Boots", "Evasion Rating: 119", "Energy Shield: 38"], "the class line has no value");
        assert_eq!(shoes.requirements, "Level 33, 26 Dex, 26 Int");
    }

    #[test]
    fn a_unique_keeps_its_mods_without_tiers_or_ranges() {
        let kaom = &recorded(include_str!("../../dev/fetch/poe1-unique.json"))[0];
        assert_eq!((kaom.name.as_str(), kaom.rarity), ("Kaom's Heart", Rarity::Unique));
        assert_eq!(texts(&kaom.mod_groups[0]), ["Has no Sockets", "34% increased Fire Damage", "+500 to maximum Life"]);
        assert!(kaom.mod_groups[0].mods.iter().all(|m| m.tier.is_none() && m.ranges.is_empty()), "1000–1000 isn't its roll");
        assert_eq!(kaom.sockets, "");
    }

    #[test]
    fn the_documented_item_fields_are_read() {
        // GGG's Item format: mods as plain text, `duplicated` for mirrored, influences by name, and
        // displayMode 3, a name with the values put in for {0}, {1}.
        let item = parse(&json!({
            "rarity": "Magic", "typeLine": "Sapphire Ring of the Seal", "ilvl": 80,
            "implicitMods": ["+25% to Cold Resistance"],
            "enchantMods": ["Allocates Constitution"],
            "corrupted": true, "duplicated": true, "identified": false,
            "influences": { "shaper": true, "hunter": true },
            "properties": [{ "name": "Grants {0} skill", "values": [["Herald of Ice", 0]], "displayMode": 3 }],
        }));
        assert_eq!((item.name.as_str(), item.type_line.as_str(), item.rarity), ("", "Sapphire Ring of the Seal", Rarity::Magic));
        assert_eq!(kinds(&item), [ModKind::Enchant, ModKind::Implicit]);
        assert!(item.corrupted && item.mirrored && !item.identified);
        assert_eq!(item.influences, ["Hunter", "Shaper"]);
        assert_eq!(item.properties[0].text, "Grants Herald of Ice skill");
    }

    #[test]
    fn missing_or_odd_fields_leave_their_part_out() {
        assert_eq!(parse(&json!({})), ListedItem { rarity: Rarity::Other, identified: true, ..ListedItem::default() });
        let odd = parse(&json!({
            "name": 7, "properties": "none", "sockets": [{ "group": "a" }],
            "explicitMods": [{ "description": "" }, 3, { "description": "+1 to Level", "domain": "veiled" }],
        }));
        assert_eq!(odd.name, "");
        assert!(odd.properties.is_empty());
        assert_eq!(odd.sockets, "S");
        let poe2_sockets = parse(&json!({ "sockets": [{ "group": 0, "type": "rune" }, { "group": 0, "type": "rune" }] }));
        assert_eq!(poe2_sockets.sockets, "S S", "PoE 2 sockets are never linked");
        let reversed = parse(
            &json!({ "explicitMods": [{ "description": "10% reduced Duration", "mods": [{ "tier": "S1", "magnitudes": [{ "min": "15", "max": "5" }] }] }] }),
        );
        assert_eq!(reversed.mod_groups[0].mods[0].ranges, [(5.0, 15.0)], "low to high");
        assert_eq!(texts(&odd.mod_groups[0]), ["+1 to Level"], "an unknown domain stays with its array's kind");
    }
}

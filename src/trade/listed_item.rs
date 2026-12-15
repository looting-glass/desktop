//! The item a listing sells, from its fetch reply (`/api/trade*/fetch/…`, each result's `item`),
//! kept as the listing's item pane shows it: its name, properties, requirements, sockets and mods
//! by kind, and nothing else of the reply. A field that's missing or not as expected leaves that
//! part out; it never fails the price check.
//!
//! The fields are GGG's item format (their API reference, *Item*), except the mods: a fetch gives
//! each as an object with its text, its `domain` (the kind, which can differ from the array it's
//! in: a fractured mod is among the explicit ones) and, for an affix, its rank and roll ranges.

mod sockets;

use crate::config::Game;
use crate::item::{ModKind, Rarity, roll_range, without_markup};
use serde::Serialize;
use serde_json::Value;
pub use sockets::Sockets;

/// A listed item, as its pane shows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListedItem {
    /// "Maelström Road"; empty where the item has no name of its own (normal and magic items).
    pub name: String,
    /// "Wyrmscale Boots", or a magic item's whole name.
    pub type_line: String,
    /// `Other` where the reply names none or one the app doesn't know.
    pub rarity: Rarity,
    /// The item's art on GGG's image server (`web.poecdn.com`), or empty for none.
    pub icon: String,
    /// `None` where the reply has none.
    pub item_level: Option<u64>,
    /// The tooltip's properties: "Quality" at "+20%", "Armour" at "119".
    pub properties: Vec<Property>,
    /// "Level 51, 48 Str, 48 Dex", or empty for none.
    pub requirements: String,
    /// PoE 1's linked sockets or PoE 2's augment sockets.
    pub sockets: Sockets,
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

/// One property of a listed item, its name and value apart, so the pane can line the values up.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Property {
    /// "Quality", without PoE 2's keyword markup; the whole line where the values are part of
    /// the sentence ("Grants Herald of Ice skill").
    pub name: String,
    /// "+20%", several joined with ", " ("10-20, 5-7"); empty for none.
    pub value: String,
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
    /// The affix's rank; `None` for mods that aren't affixes (uniques', crafted mods). A line made
    /// of two affixes keeps the first one's rank and ranges; every recorded line has one affix.
    pub rank: Option<AffixRank>,
    /// The range each value of an affix can roll in, low to high as the filter rows show them.
    /// Left empty for mods without a rank, whose numbers aren't rolls: Kaom's Heart's +500 life
    /// reads 1000–1000.
    pub ranges: Vec<(f64, f64)>,
    /// The trade stats a search finds the line by, as a stat filter's id writes them: the one it
    /// was listed under, the reply's `hash` ("fractured.stat_2250533757"), and for a fractured mod
    /// the explicit one too ("explicit.stat_2250533757"), as the trade site finds fractured mods
    /// by explicit filters. Empty where the reply has no `hash`.
    pub stats: Vec<String>,
}

/// Whether an affix is a prefix or a suffix, the letter its rank starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Affix {
    Prefix,
    Suffix,
}

impl Affix {
    /// The letter the trade site writes the affix's rank with: "P6", "S1".
    fn letter(self) -> char {
        match self {
            Affix::Prefix => 'P',
            Affix::Suffix => 'S',
        }
    }

    fn from_letter(letter: char) -> Option<Affix> {
        [Affix::Prefix, Affix::Suffix].into_iter().find(|affix| affix.letter() == letter)
    }
}

/// An affix's rank as the trade site writes it, its kind and how good it rolled among that mod's
/// ranks: "P6" is a prefix of rank 6, "S1" a suffix of the best rank. It isn't the game's tier
/// (advanced item text's "Tier: 4"), which counts its own way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AffixRank {
    pub affix: Affix,
    /// 1 the best.
    pub rank: u32,
}

impl AffixRank {
    /// "P6" or "S1"; a crafted mod's "R3" isn't an affix's.
    fn parse(code: &str) -> Option<AffixRank> {
        let mut chars = code.chars();
        let affix = Affix::from_letter(chars.next()?)?;
        Some(AffixRank { affix, rank: chars.as_str().parse().ok()? })
    }

    /// Back as the trade site writes it.
    pub fn code(self) -> String {
        format!("{}{}", self.affix.letter(), self.rank)
    }
}

impl ListedItem {
    /// Every mod line on the item, group by group.
    pub fn mods(&self) -> impl Iterator<Item = &ListedMod> {
        self.mod_groups.iter().flat_map(|group| &group.mods)
    }

    /// The listed item of a fetch result's `item`, from a search in `game`.
    pub fn from_fetch(item: &Value, game: Game) -> ListedItem {
        ListedItem {
            name: text(&item["name"]),
            type_line: text(&item["typeLine"]),
            rarity: Rarity::from_name(item["rarity"].as_str().unwrap_or_default()),
            icon: item["icon"].as_str().unwrap_or_default().to_owned(),
            item_level: item["ilvl"].as_u64(),
            properties: array(&item["properties"]).filter_map(property).collect(),
            requirements: array(&item["requirements"]).filter_map(requirement).collect::<Vec<_>>().join(", "),
            sockets: Sockets::parse(item, game),
            mod_groups: mod_groups(item),
            corrupted: item["corrupted"].as_bool().unwrap_or(false),
            mirrored: item["duplicated"].as_bool().unwrap_or(false),
            identified: item["identified"].as_bool().unwrap_or(true),
            influences: influences(&item["influences"]),
        }
    }
}

fn array(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn text(v: &Value) -> String {
    without_markup(v.as_str().unwrap_or_default()).into_owned()
}

/// A property: "Quality" and "+20%", a template with its values filled in (`displayMode` 3), or
/// the name alone where it has no values ("Boots").
fn property(p: &Value) -> Option<Property> {
    // Each value is [text, display type]; display type 1 is a value the item's mods raised.
    let augmented = array(&p["values"]).any(|v| v[1].as_u64() == Some(1));
    let (name, values) = name_and_values(p)?;
    Some(Property { name, value: values.join(", "), augmented })
}

/// A requirement: "Level 51" (`displayMode` 0), "48 Str" (1), or the name alone where it has no
/// values.
fn requirement(r: &Value) -> Option<String> {
    let (name, values) = name_and_values(r)?;
    Some(match r["displayMode"].as_u64() {
        _ if values.is_empty() => name,
        Some(1) => format!("{} {name}", values.join(", ")),
        _ => format!("{name} {}", values.join(", ")),
    })
}

/// A property's or requirement's name and its values as text, without their display types; none
/// without a name. A template's values (`displayMode` 3) are filled into its name, leaving none
/// apart: "Grants {0} skill" with "Herald of Ice".
fn name_and_values(p: &Value) -> Option<(String, Vec<String>)> {
    let name = text(&p["name"]);
    if name.is_empty() {
        return None;
    }
    let values: Vec<String> = array(&p["values"]).map(|v| text(&v[0])).collect();
    Some(match p["displayMode"].as_u64() {
        Some(3) => (filled(name, &values), Vec::new()),
        _ => (name, values),
    })
}

/// `template` with `values` in place of {0}, {1}, …
fn filled(template: String, values: &[String]) -> String {
    values.iter().enumerate().fold(template, |line, (i, value)| line.replace(&format!("{{{i}}}"), value))
}

/// The item's mods by kind, in the tooltip's order (`ModKind::ALL`): each under the kind its
/// `domain` names, or else the kind of the array it's in (`explicitMods` and the like).
fn mod_groups(item: &Value) -> Vec<ModGroup> {
    let mut groups: Vec<ModGroup> = ModKind::ALL.into_iter().map(|kind| ModGroup { kind, mods: Vec::new() }).collect();
    for in_array in ModKind::ALL {
        for m in array(&item[format!("{}Mods", in_array.name())]) {
            let kind = m["domain"].as_str().and_then(|domain| domain.parse().ok()).unwrap_or(in_array);
            if let (Some(group), Some(listed)) = (groups.iter_mut().find(|g| g.kind == kind), listed_mod(m, in_array)) {
                group.mods.push(listed);
            }
        }
    }
    groups.retain(|group| !group.mods.is_empty());
    groups
}

/// A mod given as an object with its `description` and the affixes behind it, or as plain text,
/// from the reply's array of `in_array` mods.
fn listed_mod(m: &Value, in_array: ModKind) -> Option<ListedMod> {
    let line = match m.as_str() {
        Some(plain) => without_markup(plain).into_owned(),
        None => text(&m["description"]),
    };
    if line.is_empty() {
        return None;
    }
    let affix = array(&m["mods"]).find_map(|a| Some((AffixRank::parse(a["tier"].as_str()?)?, a)));
    let ranges = affix
        .map(|(_, a)| {
            array(&a["magnitudes"])
                .filter_map(|r| Some(roll_range(r["min"].as_str()?.parse().ok()?, r["max"].as_str()?.parse().ok()?)))
                .collect()
        })
        .unwrap_or_default();
    let stats = m["hash"].as_str().and_then(|hash| hash.strip_prefix("stat.")).map(|own| found_by(own, in_array)).unwrap_or_default();
    Some(ListedMod { text: line, rank: affix.map(|(rank, _)| rank), ranges, stats })
}

/// The stats a mod listed under `own` in the reply's array of `in_array` mods is found by: its
/// own, and for a fractured mod, which the reply lists among the explicit ones, the explicit stat.
/// Desecrated mods are listed there too, but no source shows the trade site finding them by
/// explicit filters, so they keep their own.
fn found_by(own: &str, in_array: ModKind) -> Vec<String> {
    let mut stats = vec![own.to_owned()];
    if let Some((kind, stat)) = own.split_once('.')
        && kind == ModKind::Fractured.name()
        && in_array == ModKind::Explicit
    {
        stats.push(format!("{}.{stat}", in_array.name()));
    }
    stats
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
    use super::sockets::linked;
    use super::*;
    use serde_json::json;

    /// The items the mock lists for `game`, recorded from real searches.
    fn recorded(game: Game) -> Vec<ListedItem> {
        crate::mock::fetched_items(game).iter().map(|item| ListedItem::from_fetch(item, game)).collect()
    }

    fn poe1_boots() -> Vec<ListedItem> {
        recorded(Game::Poe1)
    }

    fn poe2_boots() -> Vec<ListedItem> {
        recorded(Game::Poe2)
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
        assert!(boots.icon.starts_with("https://web.poecdn.com/gen/image/") && boots.icon.ends_with("/BootsStrDex3.png"));
        let properties: Vec<(&str, &str, bool)> =
            boots.properties.iter().map(|p| (p.name.as_str(), p.value.as_str(), p.augmented)).collect();
        assert_eq!(properties, [("Quality", "+20%", true), ("Armour", "119", true), ("Evasion Rating", "119", true)]);
        assert_eq!(boots.requirements, "Level 51, 48 Str, 48 Dex");
        assert_eq!(boots.sockets, linked(&[&["W", "W", "W", "W"]]));
        assert_eq!(kinds(boots), [ModKind::Explicit]);
        assert_eq!(texts(&boots.mod_groups[0])[..2], ["7% increased Armour and Evasion", "+47 to maximum Life"]);
        assert!(!boots.corrupted && !boots.mirrored && boots.identified && boots.influences.is_empty());
    }

    #[test]
    fn affixes_keep_their_rank_and_roll_ranges() {
        let life = &poe1_boots()[0].mod_groups[0].mods[1];
        assert_eq!(
            (life.rank, life.ranges.as_slice()),
            (Some(AffixRank { affix: Affix::Prefix, rank: 6 }), [(40.0, 54.0)].as_slice()),
            "Stalwart, P6"
        );
        assert_eq!(life.stats, ["explicit.stat_3299347043"], "the trade stat it was listed under");
        let lightning = &poe1_boots()[0].mod_groups[0].mods[4];
        assert_eq!(
            (lightning.rank, lightning.ranges.as_slice()),
            (Some(AffixRank { affix: Affix::Suffix, rank: 8 }), [(6.0, 11.0)].as_slice()),
            "of the Cloud, S8"
        );
    }

    #[test]
    fn affix_ranks_read_as_the_trade_site_writes_them() {
        assert_eq!(AffixRank::parse("P6"), Some(AffixRank { affix: Affix::Prefix, rank: 6 }));
        assert_eq!(AffixRank::parse("S12"), Some(AffixRank { affix: Affix::Suffix, rank: 12 }));
        for not_a_rank in ["R3", "P", "", "Px", "6"] {
            assert_eq!(AffixRank::parse(not_a_rank), None, "{not_a_rank:?}");
        }
        assert_eq!(AffixRank { affix: Affix::Suffix, rank: 1 }.code(), "S1");
    }

    #[test]
    fn crafted_mods_are_a_group_of_their_own_without_an_affix_rank() {
        let boots = &poe1_boots()[6];
        assert_eq!(kinds(boots), [ModKind::Explicit, ModKind::Crafted]);
        let crafted = &boots.mod_groups[1].mods[0];
        assert_eq!((crafted.text.as_str(), crafted.rank), ("+51 to maximum Life", None), "R3 isn't an affix's");
        assert!(crafted.ranges.is_empty());
        assert_eq!(poe1_boots()[8].sockets, linked(&[&["W", "W"], &["W"]]), "two linked and one apart");
    }

    #[test]
    fn a_poe2_rare_has_its_rune_fractured_and_desecrated_mods_apart() {
        let shoes = &poe2_boots()[0];
        assert_eq!((shoes.name.as_str(), shoes.type_line.as_str()), ("Foe Trail", "Hunting Shoes"));
        assert_eq!(kinds(shoes), [ModKind::Rune, ModKind::Fractured, ModKind::Explicit, ModKind::Desecrated]);
        assert_eq!(texts(&shoes.mod_groups[0])[0], "+10% to Fire Resistance", "without PoE 2's keyword markup");
        assert_eq!(texts(&shoes.mod_groups[1]), ["15% increased Movement Speed"], "among the explicit mods in the reply");
        assert_eq!(
            shoes.mod_groups[1].mods[0].stats,
            ["fractured.stat_2250533757", "explicit.stat_2250533757"],
            "found by its own stat and, listed among them, the explicit one"
        );
        assert_eq!(shoes.mod_groups[0].mods[0].stats, ["rune.stat_3372524247"], "a rune mod is a rune mod's alone");
        assert_eq!(texts(&shoes.mod_groups[3]), ["+54 to Evasion Rating", "+16 to maximum Energy Shield"]);
        assert_eq!(shoes.mod_groups[3].mods[0].stats, ["desecrated.stat_53045048"], "listed among the explicit mods, found by its own");
        let Sockets::Augment { slots } = &shoes.sockets else { panic!("PoE 2 boots have augment sockets") };
        assert_eq!(slots.len(), 1, "one socket");
        assert_eq!(slots[0].name, "Lesser Desert Rune");
        assert!(slots[0].icon.ends_with("/FireRuneTier1.png"));
        let properties: Vec<(&str, &str)> = shoes.properties.iter().map(|p| (p.name.as_str(), p.value.as_str())).collect();
        assert_eq!(properties, [("Boots", ""), ("Evasion Rating", "119"), ("Energy Shield", "38")], "the class line has no value");
        assert_eq!(shoes.requirements, "Level 33, 26 Dex, 26 Int");
    }

    #[test]
    fn a_unique_keeps_its_mods_without_ranks_or_ranges() {
        let kaom = &recorded(Game::Poe1).into_iter().find(|item| item.name == "Kaom's Heart").unwrap();
        assert_eq!(kaom.rarity, Rarity::Unique);
        assert_eq!(texts(&kaom.mod_groups[0]), ["Has no Sockets", "34% increased Fire Damage", "+500 to maximum Life"]);
        assert!(kaom.mod_groups[0].mods.iter().all(|m| m.rank.is_none() && m.ranges.is_empty()), "1000–1000 isn't its roll");
        assert_eq!(kaom.sockets, Sockets::None);
    }

    #[test]
    fn the_documented_item_fields_are_read() {
        // GGG's Item format: mods as plain text, `duplicated` for mirrored, influences by name, and
        // displayMode 3, a name with the values put in for {0}, {1}.
        let item = ListedItem::from_fetch(
            &json!({
            "rarity": "Magic", "typeLine": "Sapphire Ring of the Seal", "ilvl": 80,
            "implicitMods": ["+25% to Cold Resistance"],
            "enchantMods": ["Allocates Constitution"],
            "corrupted": true, "duplicated": true, "identified": false,
            "influences": { "shaper": true, "hunter": true },
            "properties": [{ "name": "Grants {0} skill", "values": [["Herald of Ice", 0]], "displayMode": 3 }],
            }),
            Game::Poe1,
        );
        assert_eq!((item.name.as_str(), item.type_line.as_str(), item.rarity), ("", "Sapphire Ring of the Seal", Rarity::Magic));
        assert_eq!(kinds(&item), [ModKind::Enchant, ModKind::Implicit]);
        assert!(item.corrupted && item.mirrored && !item.identified);
        assert_eq!(item.influences, ["Hunter", "Shaper"]);
        assert_eq!((item.properties[0].name.as_str(), item.properties[0].value.as_str()), ("Grants Herald of Ice skill", ""));
    }

    #[test]
    fn missing_or_odd_fields_leave_their_part_out() {
        assert_eq!(
            ListedItem::from_fetch(&json!({}), Game::Poe1),
            ListedItem { rarity: Rarity::Other, identified: true, ..ListedItem::default() }
        );
        let odd = ListedItem::from_fetch(
            &json!({
            "name": 7, "properties": "none", "sockets": [{ "group": "a" }],
            "explicitMods": [{ "description": "" }, 3, { "description": "+1 to Level", "domain": "veiled" }],
            }),
            Game::Poe1,
        );
        assert_eq!(odd.name, "");
        assert!(odd.properties.is_empty());
        assert_eq!(odd.sockets, Sockets::None, "a socket without a colour");
        let reversed = ListedItem::from_fetch(
            &json!({ "explicitMods": [{ "description": "10% reduced Duration", "mods": [{ "tier": "S1", "magnitudes": [{ "min": "15", "max": "5" }] }] }] }),
            Game::Poe1,
        );
        assert_eq!(reversed.mod_groups[0].mods[0].ranges, [(5.0, 15.0)], "low to high");
        assert_eq!(texts(&odd.mod_groups[0]), ["+1 to Level"], "an unknown domain stays with its array's kind");
    }
}

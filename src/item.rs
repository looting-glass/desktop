//! Parser for the text PoE 1 / PoE 2 put on the clipboard when you press Ctrl+C on an item.

use crate::named_enum::named_enum;
use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

/// A number as items and trade stats write them: "52", "3.5".
pub const NUMBER: &str = r"\d+(?:\.\d+)?";
static NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(NUMBER).unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rarity {
    #[default]
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    DivinationCard,
    Other,
}

// Named as the game and the trade site write them.
named_enum!(Rarity, "rarity", {
    Normal => "Normal",
    Magic => "Magic",
    Rare => "Rare",
    Unique => "Unique",
    Currency => "Currency",
    Gem => "Gem",
    DivinationCard => "Divination Card",
    Other => "Other",
});

impl Rarity {
    /// The rarity the game and the trade site name ("Rare", "Divination Card"); `Other` for one
    /// the app doesn't know ("Sanctified").
    pub fn from_name(name: &str) -> Rarity {
        name.parse().unwrap_or(Rarity::Other)
    }

    /// Sold by its name alone, so poe.ninja and the bulk exchange price it. Other items are priced
    /// by their rolls, through the trade search.
    pub fn has_market_prices(self) -> bool {
        matches!(self, Rarity::Currency | Rarity::DivinationCard | Rarity::Normal | Rarity::Gem | Rarity::Other)
    }

    /// Gear: items with a base type and mods, as opposed to currency, gems and cards.
    pub fn is_gear(self) -> bool {
        matches!(self, Rarity::Normal | Rarity::Magic | Rarity::Rare | Rarity::Unique)
    }
}

/// Where a mod comes from, as the game's tooltip groups them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModKind {
    Enchant,
    Implicit,
    Rune,
    /// A skill the item grants at a level: "Grants Skill: Level 17 Skeletal Warrior Minion".
    Skill,
    Fractured,
    Explicit,
    Desecrated,
    Crafted,
    /// A relic's mod, for the Trial of the Sekhemas: "10% increased Honour restored".
    Sanctum,
}

// Named as the trade API's `/data/stats` groups and a fetched mod's `domain`; `ALL` runs in the
// tooltip's order.
named_enum!(ModKind, "mod kind", {
    Enchant => "enchant",
    Implicit => "implicit",
    Rune => "rune",
    Skill => "skill",
    Fractured => "fractured",
    Explicit => "explicit",
    Desecrated => "desecrated",
    Crafted => "crafted",
    Sanctum => "sanctum",
});

impl ModKind {
    /// The kind as the overlay names it, beside a mod's filter.
    pub fn title(self) -> &'static str {
        match self {
            ModKind::Enchant => "Enchant",
            ModKind::Implicit => "Implicit",
            ModKind::Rune => "Rune",
            ModKind::Skill => "Skill",
            ModKind::Fractured => "Fractured",
            ModKind::Explicit => "Explicit",
            ModKind::Desecrated => "Desecrated",
            ModKind::Crafted => "Crafted",
            ModKind::Sanctum => "Sanctum",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Mod {
    pub kind: ModKind,
    pub text: String,
    /// Text with numbers replaced by `#`, the format the trade API uses.
    pub template: String,
    pub values: Vec<f64>,
    /// Advanced descriptions (Ctrl+Alt+C) only: the mod's tier (1 is the best, in both games)
    /// and the possible range of each rolled value, e.g. `+52(50-59)` -> `(50, 59)`.
    pub tier: Option<u32>,
    pub ranges: Vec<(f64, f64)>,
}

impl Mod {
    /// The mod of one stat written over several lines ("Adds an Otherworldy Breach to a Map",
    /// "5 uses remaining"): their texts on lines of their own, their numbers in order. `lines` is
    /// never empty.
    pub fn joined(lines: &[Mod]) -> Mod {
        let join = |part: fn(&Mod) -> &str| lines.iter().map(part).collect::<Vec<_>>().join("\n");
        Mod {
            kind: lines[0].kind,
            text: join(|m| &m.text),
            template: join(|m| &m.template),
            values: lines.iter().flat_map(|m| m.values.iter().copied()).collect(),
            tier: lines[0].tier,
            ranges: lines.iter().flat_map(|m| m.ranges.iter().copied()).collect(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Item {
    pub class: String,
    pub rarity: Rarity,
    pub name: Option<String>,
    pub base: String,
    pub item_level: Option<u32>,
    pub gem_level: Option<u32>,
    pub quality: Option<u32>,
    /// Why gear the game names "Exceptional" is exceptional; only PoE 2 names any.
    pub exceptional: Option<Exceptional>,
    pub stack_size: Option<u32>,
    pub corrupted: bool,
    pub unidentified: bool,
    /// Item shows local defence/weapon properties, so local stat variants should be preferred.
    pub has_local_props: bool,
    /// Defences, block and Spirit as trade filter keys:
    /// ("ar"|"ev"|"es"|"ward"|"block"|"spirit", value).
    pub props: Vec<(&'static str, f64)>,
    pub weapon: Option<Weapon>,
    pub mods: Vec<Mod>,
    /// "Sockets:" line. PoE 1: "R-G-B B" (groups of linked sockets); PoE 2: "S S" (rune sockets).
    pub sockets: Option<String>,
    /// PoE 1 influences as trade names: "shaper", "elder", "crusader", "hunter", "redeemer", "warlord".
    pub influences: Vec<&'static str>,
    /// Special item kinds as trade `misc_filters` keys: "fractured_item", "synthesised_item",
    /// "searing_item", "tangled_item", "veiled".
    pub flags: Vec<&'static str>,
    /// PoE 1 maps and PoE 2 waystones: tier and the area's bonuses.
    pub map: Option<MapInfo>,
}

/// Map/waystone tier (from "Map (Tier 12)") and the area's bonus lines as (label, percent):
/// ("Atlas Drops", 46), ("Item Rarity", 28), ("Monster Pack Size", 18) in PoE 1; "Pack Size",
/// "Monster Rarity", "Waystone Drop Chance" … in PoE 2.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapInfo {
    pub tier: Option<u32>,
    pub bonuses: Vec<(String, u32)>,
    /// A PoE 1 map's blight, which sells it apart from a plain one of its tier.
    pub blight: Option<Blight>,
}

/// How blighted a PoE 1 map is, as its name says: "Blighted Map (Tier 12)", "Blight-ravaged Map
/// (Tier 16)".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blight {
    Blighted,
    Ravaged,
}

impl Blight {
    /// The blight a map's base line names, if any, and the line without it. A magic map, whose
    /// one name line has its affixes, names it among them: "Fecund Blighted Map (Tier 16) of Toughness".
    fn split(base: &str) -> Option<(Blight, String)> {
        [("Blighted ", Blight::Blighted), ("Blight-ravaged ", Blight::Ravaged)].into_iter().find_map(|(word, blight)| {
            let (at, _) = base.match_indices(word).find(|&(at, _)| at == 0 || base[..at].ends_with(' '))?;
            Some((blight, format!("{}{}", &base[..at], &base[at + word.len()..])))
        })
    }
}

/// Weapon damage lines, as average damage per hit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Weapon {
    pub phys: f64,
    pub ele: f64,
    pub chaos: f64,
    pub aps: f64,
    pub crit: f64,
}

static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-(\d+)").unwrap());

/// Sum of the averages of every `a-b` range on the line.
fn avg_ranges(s: &str) -> f64 {
    RANGE.captures_iter(s).map(|c| (c[1].parse::<f64>().unwrap_or(0.0) + c[2].parse::<f64>().unwrap_or(0.0)) / 2.0).sum()
}

fn first_float(s: &str) -> f64 {
    NUM.find(s).and_then(|m| m.as_str().parse().ok()).unwrap_or(0.0)
}

/// The most quality currency gives an item (20%): anything past it took more than currency.
pub const CURRENCY_QUALITY: u32 = 20;

/// What makes an exceptional item exceptional, and so what it sells for beyond its base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exceptional {
    /// Over [`CURRENCY_QUALITY`].
    Quality,
    /// More sockets than its base can have.
    Sockets,
}

impl Exceptional {
    /// Why an item with `quality` is exceptional. Its name doesn't say, and a base's normal socket
    /// count is in no data we have, so: over 20% quality is the quality, and otherwise it can
    /// only be the sockets.
    fn of(quality: Option<u32>) -> Self {
        if quality.is_some_and(|q| q > CURRENCY_QUALITY) { Self::Quality } else { Self::Sockets }
    }
}

impl Item {
    /// Number of sockets (any colour, including rune sockets).
    pub fn socket_count(&self) -> u32 {
        self.sockets.as_deref().map_or(0, |s| s.chars().filter(|c| c.is_ascii_alphabetic()).count() as u32)
    }

    /// Size of the largest group of linked sockets (PoE 1).
    pub fn max_links(&self) -> u32 {
        self.sockets
            .as_deref()
            .map_or(0, |s| s.split_whitespace().map(|g| g.split('-').filter(|x| !x.is_empty()).count() as u32).max().unwrap_or(0))
    }

    /// A PoE 1 map or PoE 2 waystone: what the map check works on.
    pub fn is_map(&self) -> bool {
        matches!(self.class.as_str(), "Maps" | "Waystones")
    }

    /// A PoE 2 waystone.
    pub fn is_waystone(&self) -> bool {
        self.class == "Waystones"
    }

    pub fn display_name(&self) -> String {
        match &self.name {
            Some(n) => format!("{n} — {}", self.base),
            None => self.base.clone(),
        }
    }
}

/// Properties by the start of their line, with their trade filter key.
const PROPERTIES: &[(&str, &str)] = &[
    ("Armour: ", "ar"),
    ("Evasion Rating: ", "ev"),
    ("Evasion: ", "ev"),
    ("Energy Shield: ", "es"),
    ("Ward: ", "ward"),
    ("Chance to Block: ", "block"),
    ("Block chance: ", "block"),
    ("Spirit: ", "spirit"),
];

const LOCAL_PROPS: &[&str] = &[
    "Armour:",
    "Evasion Rating:",
    "Evasion:",
    "Energy Shield:",
    "Ward:",
    "Physical Damage:",
    "Elemental Damage:",
    "Chaos Damage:",
    "Attacks per Second:",
    "Critical Strike Chance:",
    "Critical Hit Chance:",
    "Block chance:",
    "Chance to Block:",
    "Spirit:",
];

/// Lines PoE 1 adds at the end of influenced items.
const INFLUENCES: &[(&str, &str)] = &[
    ("Shaper Item", "shaper"),
    ("Elder Item", "elder"),
    ("Crusader Item", "crusader"),
    ("Hunter Item", "hunter"),
    ("Redeemer Item", "redeemer"),
    ("Warlord Item", "warlord"),
];

/// Lines that mark special items, with their trade `misc_filters` key.
const FLAG_LINES: &[(&str, &str)] = &[
    ("Fractured Item", "fractured_item"),
    ("Synthesised Item", "synthesised_item"),
    ("Searing Exarch Item", "searing_item"),
    ("Eater of Worlds Item", "tangled_item"),
];

const SUFFIXES: &[(&str, ModKind)] = &[
    (" (implicit)", ModKind::Implicit),
    (" (crafted)", ModKind::Crafted),
    (" (enchant)", ModKind::Enchant),
    (" (fractured)", ModKind::Fractured),
    (" (rune)", ModKind::Rune),
    (" (desecrated)", ModKind::Desecrated),
];

/// A skill an item grants: "Grants Skill: Level 17 Skeletal Warrior Minion".
const GRANTED_SKILL: &str = "Grants Skill: ";

/// The starts of mod lines written "<label>: <stat>", which would otherwise read as properties.
const LABELLED_MODS: &[&str] = &["Added Small Passive Skills grant: ", "Added Small Passive Skills also grant: ", GRANTED_SKILL];

fn leading_num(s: &str) -> Option<u32> {
    let s: String = s.chars().filter(|c| *c != ',' && *c != '+').collect();
    NUM.find(&s)?.as_str().split('.').next()?.parse().ok()
}

pub fn parse(text: &str) -> Option<Item> {
    let text = text.replace("\r\n", "\n");
    let sections: Vec<Vec<&str>> = text
        .split("--------")
        .map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>())
        .filter(|s| !s.is_empty())
        .collect();
    let head = sections.first()?;

    let mut it = Item::default();
    let mut i = 0;
    if let Some(c) = head[0].strip_prefix("Item Class: ") {
        it.class = c.to_string();
        i = 1;
    }
    it.rarity = Rarity::from_name(head.get(i)?.strip_prefix("Rarity: ")?);
    let names = &head[i + 1..];
    match names {
        [] => return None,
        [base] => it.base = base.to_string(),
        [name, base, ..] => {
            it.name = Some(name.to_string());
            it.base = base.to_string();
        }
    }
    let base = base_type(&it.base);
    // PoE 2 gear with over 20% quality or extra sockets: "Exceptional Sekheman Crest Shield".
    // Currency in both games has the word in its name: "Exceptional Eldritch Ember".
    let exceptional_base = base.strip_prefix("Exceptional ").filter(|_| it.rarity.is_gear());
    let exceptional_name = exceptional_base.is_some();
    it.base = exceptional_base.unwrap_or(base).to_string();

    let is_map = matches!(it.class.as_str(), "Maps" | "Waystones");
    if is_map {
        // "Map (Tier 12)" / "Waystone (Tier 15)": the base names only the tier.
        if let Some(t) = it.base.split("(Tier ").nth(1).and_then(leading_num) {
            it.map.get_or_insert_with(MapInfo::default).tier = Some(t);
        }
        // Only PoE 1 maps are blighted; a waystone's name never says so.
        if !it.is_waystone()
            && let Some((blight, base)) = Blight::split(&it.base)
        {
            it.base = base;
            it.map.get_or_insert_with(MapInfo::default).blight = Some(blight);
        }
    }
    let unlabelled = unlabelled_kind(&it.class);
    for sec in &sections[1..] {
        let is_requirements = sec[0].starts_with("Requirements");
        // Advanced descriptions put the mod kind and tier in a `{ … }` header above its line(s);
        // a hybrid mod has several lines under one header.
        let mut header: Option<ModKind> = None;
        let mut header_tier: Option<u32> = None;
        for &line in sec {
            if line.starts_with('{') {
                header = header_kind(line);
                header_tier = TIER.captures(line).and_then(|c| c[1].parse().ok());
            } else if let Some(v) = line.strip_prefix("Item Level: ") {
                it.item_level = leading_num(v);
            } else if let Some(v) = line.strip_prefix("Level: ") {
                if it.rarity == Rarity::Gem && !is_requirements && it.gem_level.is_none() {
                    it.gem_level = leading_num(v);
                }
            } else if let Some(v) = line.strip_prefix("Map Tier: ").or(line.strip_prefix("Waystone Tier: ")) {
                it.map.get_or_insert_with(MapInfo::default).tier = leading_num(v);
            } else if let Some(c) = MAP_BONUS.captures(line).filter(|_| is_map) {
                let bonus = (c[1].to_string(), c[2].parse().unwrap_or(0));
                it.map.get_or_insert_with(MapInfo::default).bonuses.push(bonus);
            } else if is_map && line.ends_with('.') {
                // "Travel to this Map by using it in a personal Map Device. …": usage text, not a mod.
            } else if let Some(v) = line.strip_prefix("Quality: ") {
                it.quality = leading_num(v);
            } else if let Some(v) = line.strip_prefix("Stack Size: ") {
                it.stack_size = leading_num(v.split('/').next().unwrap_or(v));
            } else if line == "Corrupted" {
                it.corrupted = true;
            } else if line == "Unidentified" {
                it.unidentified = true;
            } else if let Some(v) = line.strip_prefix("Sockets: ") {
                it.sockets = Some(v.trim().to_string());
            } else if let Some((_, inf)) = INFLUENCES.iter().find(|(l, _)| *l == line) {
                it.influences.push(inf);
            } else if let Some((_, flag)) = FLAG_LINES.iter().find(|(l, _)| *l == line) {
                if !it.flags.contains(flag) {
                    it.flags.push(flag);
                }
            } else if line == "Veiled Prefix" || line == "Veiled Suffix" {
                // An unrevealed veiled mod: no stat to search, but the trade site can filter on it.
                if !it.flags.contains(&"veiled") {
                    it.flags.push("veiled");
                }
            } else if LOCAL_PROPS.iter().any(|p| line.starts_with(p)) {
                it.has_local_props = true;
                let w = it.weapon.get_or_insert_with(Weapon::default);
                if let Some(v) = line.strip_prefix("Physical Damage: ") {
                    w.phys = avg_ranges(v);
                } else if let Some(v) = line.strip_prefix("Elemental Damage: ") {
                    w.ele = avg_ranges(v);
                } else if let Some(v) = line.strip_prefix("Chaos Damage: ") {
                    w.chaos = avg_ranges(v);
                } else if let Some(v) = line.strip_prefix("Attacks per Second: ") {
                    w.aps = first_float(v);
                } else if let Some(v) = line.strip_prefix("Critical Strike Chance: ").or(line.strip_prefix("Critical Hit Chance: ")) {
                    w.crit = first_float(v);
                }
                if let Some((p, key)) = PROPERTIES.iter().find(|(p, _)| line.starts_with(p))
                    && let Some(v) = leading_num(&line[p.len()..])
                {
                    it.props.push((key, v as f64));
                }
            } else if (!line.contains(": ") || LABELLED_MODS.iter().any(|label| line.starts_with(label))) && !is_requirements {
                let mut m = parse_mod(line, header.unwrap_or(unlabelled));
                m.tier = header_tier;
                it.mods.push(m);
            }
        }
    }
    it.exceptional = exceptional_name.then(|| Exceptional::of(it.quality));
    Some(it)
}

/// The base type in an item's base line, without the words the game writes before it for quality
/// ("Superior") and for synthesised items.
fn base_type(line: &str) -> &str {
    let mut base = line;
    for prefix in ["Superior ", "Synthesised "] {
        base = base.strip_prefix(prefix).unwrap_or(base);
    }
    base
}

/// The kind of an item's mod lines that nothing else names: explicit, but a relic's are the trade
/// site's sanctum stats.
fn unlabelled_kind(class: &str) -> ModKind {
    if class == "Relics" { ModKind::Sanctum } else { ModKind::Explicit }
}

fn header_kind(header: &str) -> Option<ModKind> {
    let h = header.to_lowercase();
    if h.contains("implicit") {
        Some(ModKind::Implicit)
    } else if h.contains("desecrated") {
        Some(ModKind::Desecrated)
    } else if h.contains("fractured") {
        Some(ModKind::Fractured)
    } else if h.contains("crafted") {
        Some(ModKind::Crafted)
    } else {
        None
    }
}

/// `[Presence|Presence]` / `[Presence]` keyword markup -> plain word.
static KEYWORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(?:[^\]|]*\|)?([^\]]*)\]").unwrap());
/// Roll ranges from advanced descriptions: `13(10-15)` -> `13`, keeping `10` and `15`. Either end
/// can be negative: `3(10--10)% reduced` rolls from 10% reduced to 10% increased.
static ROLL_RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)").unwrap());
/// A map's area bonus line: "Atlas Drops: +46% (augmented)".
static MAP_BONUS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Z][A-Za-z ]+): \+(\d+)%").unwrap());
/// `(Tier: 4)` in an advanced description's mod header. Crafted mods have a `(Rank: N)` instead.
static TIER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(Tier: (\d+)\)").unwrap());

/// `text` without PoE 2's keyword markup: "+54 to [Evasion] Rating" reads "+54 to Evasion Rating".
pub fn without_markup(text: &str) -> Cow<'_, str> {
    KEYWORD.replace_all(text, "$1")
}

/// `text` with its numbers as `#`, as the trade site writes a stat that rolls them: "+52 to
/// maximum Life" reads "+# to maximum Life".
pub fn template(text: &str) -> String {
    NUM.replace_all(text, "#").into_owned()
}

/// A roll range low to high: some are listed high to low ("28(30-25)% less Cooldown Recovery
/// Rate").
pub fn roll_range(a: f64, b: f64) -> (f64, f64) {
    (a.min(b), a.max(b))
}

/// Roll ranges as the overlay writes them: "40–49", a mod with two values "1–2, 3–4", and a
/// value that can only roll one way, as PoE 2's 15% movement speed tier, "15".
pub fn ranges_text(ranges: &[(f64, f64)]) -> String {
    let range = |&(low, high): &(f64, f64)| {
        if low == high { number_text(low) } else { format!("{}–{}", number_text(low), number_text(high)) }
    };
    ranges.iter().map(range).collect::<Vec<_>>().join(", ")
}

/// A mod's values as the overlay writes them: "38", a mod with two values "3, 7".
pub fn values_text(values: &[f64]) -> String {
    values.iter().map(|&value| number_text(value)).collect::<Vec<_>>().join(", ")
}

/// 40 as "40", 0.5 as "0.5".
fn number_text(x: f64) -> String {
    if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") }
}

/// The mod on `line`, of the kind its suffix names, else a skill granted at a level, else
/// `unlabelled`: what its advanced description header or its item says.
fn parse_mod(line: &str, unlabelled: ModKind) -> Mod {
    let mut kind = None;
    // Advanced descriptions flag some map mods: "Area has increased monster variety — Unscalable Value".
    let line = line.strip_suffix(" — Unscalable Value").unwrap_or(line);
    let clean = without_markup(line);
    let ranges = ROLL_RANGE.captures_iter(&clean).filter_map(|c| Some(roll_range(c[2].parse().ok()?, c[3].parse().ok()?))).collect();
    let clean = ROLL_RANGE.replace_all(&clean, "$1").into_owned();
    let line = clean.as_str();
    let mut text = line;
    for (suf, k) in SUFFIXES {
        if let Some(t) = line.strip_suffix(suf) {
            kind = Some(*k);
            text = t;
            break;
        }
    }
    // A skill granted without a level, such as a shield's "Grants Skill: Raise Shield", isn't a
    // skill stat: the trade site lists only the levelled ones there.
    let granted_at_a_level = text.strip_prefix(GRANTED_SKILL).is_some_and(|skill| skill.starts_with("Level "));
    let kind = kind.unwrap_or(if granted_at_a_level { ModKind::Skill } else { unlabelled });
    Mod {
        kind,
        text: text.to_string(),
        template: template(text),
        values: NUM.find_iter(text).filter_map(|m| m.as_str().parse().ok()).collect(),
        tier: None,
        ranges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_sold_by_their_name_get_market_prices() {
        use Rarity::*;
        for rarity in [Currency, DivinationCard, Normal, Gem, Other] {
            assert!(rarity.has_market_prices(), "{rarity:?}");
        }
        for rarity in [Magic, Rare, Unique] {
            assert!(!rarity.has_market_prices(), "{rarity:?}: priced by their rolls, through the trade search");
        }
    }

    const RING: &str = "Item Class: Rings\nRarity: Rare\nDusk Loop\nRuby Ring\n--------\nRequirements:\nLevel: 40\n--------\nItem Level: 75\n--------\n+29% to Fire Resistance (implicit)\n--------\n+52 to maximum Life\nAdds 3 to 7 Fire Damage to Attacks\n--------\nCorrupted\n";

    #[test]
    fn parses_rare() {
        let it = parse(RING).unwrap();
        assert_eq!(it.rarity, Rarity::Rare);
        assert_eq!(it.name.as_deref(), Some("Dusk Loop"));
        assert_eq!(it.base, "Ruby Ring");
        assert_eq!(it.item_level, Some(75));
        assert!(it.corrupted);
        let boots =
            parse("Item Class: Boots\nRarity: Rare\nX\nY Boots\n--------\nArmour: 67 (augmented)\nEvasion Rating: 60\n--------\n").unwrap();
        assert_eq!(boots.props, vec![("ar", 67.0), ("ev", 60.0)]);
        let axe = parse("Item Class: Two Hand Axes\nRarity: Rare\nX\nY Axe\n--------\nPhysical Damage: 10-20 (augmented)\nElemental Damage: 5-15 (augmented), 1-3 (augmented)\nAttacks per Second: 1.50\n--------\n").unwrap();
        let w = axe.weapon.unwrap();
        assert_eq!((w.phys, w.ele, w.aps), (15.0, 12.0, 1.5));
        assert_eq!(it.mods.len(), 3);
        assert_eq!(it.mods[0].kind, ModKind::Implicit);
        assert_eq!(it.mods[0].template, "+#% to Fire Resistance");
        assert_eq!(it.mods[2].template, "Adds # to # Fire Damage to Attacks");
        assert_eq!(it.mods[2].values, vec![3.0, 7.0]);
    }

    #[test]
    fn parses_poe2_advanced_description() {
        let it = parse(include_str!("../dev/sceptre-poe2.txt")).unwrap();
        assert!(it.has_local_props, "Spirit: makes increased Spirit local");
        assert_eq!(it.props, vec![("spirit", 144.0)]);
        let t: Vec<(&str, &str)> = it.mods.iter().map(|m| (m.kind.name(), m.template.as_str())).collect();
        assert_eq!(
            t,
            vec![
                ("rune", "Minions in your Presence have Onslaught while you are on Low Runic Ward"),
                ("skill", "Grants Skill: Level # Skeletal Warrior Minion"),
                ("explicit", "Allies in your Presence deal #% increased Damage"),
                ("explicit", "+# to maximum Mana"),
                ("desecrated", "#% increased Spirit"),
                ("explicit", "#% increased Presence Area of Effect"),
                ("explicit", "Allies in your Presence have #% increased Attack Speed"),
                ("explicit", "+# to Level of all Minion Skills"),
            ]
        );
        assert_eq!(it.mods[2].values, vec![74.0]);
        assert_eq!((it.mods[0].tier, it.mods[0].ranges.len()), (None, 0), "rune mods have no header");
        assert_eq!((it.mods[2].tier, &it.mods[2].ranges), (Some(4), &vec![(65.0, 74.0)]));
        assert_eq!((it.mods[3].tier, &it.mods[3].ranges), (Some(11), &vec![(10.0, 14.0)]));
        assert_eq!((it.mods[7].tier, it.mods[7].ranges.len()), (Some(1), 0), "fixed value, no range");
    }

    #[test]
    fn a_granted_skill_with_a_level_is_a_skill_mod() {
        // The trade site lists "Grants Skill: Level # Skeletal Warrior Minion" among its skill
        // stats. A shield's skill has no level on the item, and no such stat.
        let sceptre = parse(include_str!("../dev/sceptre-poe2.txt")).unwrap();
        let skill = &sceptre.mods[1];
        assert_eq!(
            (skill.kind, skill.text.as_str(), &skill.values),
            (ModKind::Skill, "Grants Skill: Level 17 Skeletal Warrior Minion", &vec![17.0])
        );
        let shield = parse(include_str!("../dev/exceptional-poe2.txt")).unwrap();
        let t: Vec<(ModKind, &str)> = shield.mods.iter().map(|m| (m.kind, m.text.as_str())).collect();
        assert_eq!(t, [(ModKind::Explicit, "Grants Skill: Raise Shield")]);
    }

    #[test]
    fn a_relics_mods_are_sanctum_mods() {
        let relic = parse(include_str!("../dev/relic-poe2.txt")).unwrap();
        let t: Vec<(ModKind, &str)> = relic.mods.iter().map(|m| (m.kind, m.template.as_str())).collect();
        assert_eq!(
            t,
            [
                (ModKind::Sanctum, "#% increased Honour restored"),
                (ModKind::Sanctum, "#% increased maximum Honour"),
                // Usage text reads as a mod line; it finds no stat, so it's left out of the search.
                (ModKind::Sanctum, "Place this item on the Relic Altar at the start of the Trial of the Sekhemas"),
            ]
        );
    }

    #[test]
    fn parses_poe1_advanced_description() {
        let it = parse("Item Class: Boots\nRarity: Rare\nX\nSlink Boots\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Virile\" (Tier: 4) — Life }\n+52(50-59) to maximum Life\n{ Master Crafted Suffix Modifier \"of Craft\" (Rank: 1) }\n+29(28-35)% to Lightning Resistance (crafted)\n").unwrap();
        let t: Vec<(&str, &str)> = it.mods.iter().map(|m| (m.kind.name(), m.template.as_str())).collect();
        assert_eq!(t, vec![("explicit", "+# to maximum Life"), ("crafted", "+#% to Lightning Resistance")]);
        assert_eq!(it.mods[0].values, vec![52.0]);
        assert_eq!((it.mods[0].tier, &it.mods[0].ranges), (Some(4), &vec![(50.0, 59.0)]));
        assert_eq!(it.mods[1].tier, None, "crafted mods have a rank, not a tier");
        // Plain Ctrl+C text has neither.
        let plain = parse(RING).unwrap();
        assert!(plain.mods.iter().all(|m| m.tier.is_none() && m.ranges.is_empty()));
    }

    #[test]
    fn hybrid_and_two_value_mods_keep_tier_and_ranges() {
        let it = parse("Item Class: Body Armours\nRarity: Rare\nX\nY\n--------\nItem Level: 84\n--------\n{ Prefix Modifier \"Rhino's\" (Tier: 1) — Defences, Life }\n+28(24-28) to Armour\n+27(24-28) to maximum Life\n{ Suffix Modifier \"of Ire\" (Tier: 3) — Damage }\nAdds 6(5-7) to 12(11-13) Fire Damage to Attacks\n").unwrap();
        assert_eq!(it.mods.iter().map(|m| m.tier).collect::<Vec<_>>(), vec![Some(1), Some(1), Some(3)]);
        assert_eq!(it.mods[2].ranges, vec![(5.0, 7.0), (11.0, 13.0)]);
        assert_eq!(it.mods[2].values, vec![6.0, 12.0]);
    }

    #[test]
    fn values_read_as_the_mod_writes_them() {
        assert_eq!(values_text(&[38.0]), "38");
        assert_eq!(values_text(&[3.0, 7.0]), "3, 7");
        assert_eq!(values_text(&[0.5]), "0.5");
        assert_eq!(values_text(&[]), "");
    }

    #[test]
    fn roll_ranges_read_low_to_high_and_drop_needless_decimals() {
        assert_eq!(ranges_text(&[(40.0, 49.0)]), "40–49");
        assert_eq!(ranges_text(&[(5.0, 7.0), (11.0, 13.0)]), "5–7, 11–13");
        assert_eq!(ranges_text(&[(0.5, 1.5)]), "0.5–1.5");
        assert_eq!(ranges_text(&[(15.0, 15.0)]), "15", "one value, no range");
        assert_eq!(ranges_text(&[]), "");
    }

    #[test]
    fn parses_maps_and_waystones() {
        // Real Ctrl+Alt+C text from the game (PoE 1 3.27, PoE 2 0.4).
        let map = parse(include_str!("../dev/map.txt")).unwrap();
        assert!(map.is_map() && !map.is_waystone());
        let info = map.map.clone().unwrap();
        assert_eq!(info.tier, Some(12), "from the base, Map (Tier 12)");
        let b = |l: &str, v: u32| (l.to_string(), v);
        assert_eq!(info.bonuses, vec![b("Atlas Drops", 46), b("Item Rarity", 28), b("Monster Pack Size", 18)]);
        let t: Vec<&str> = map.mods.iter().map(|m| m.template.as_str()).collect();
        assert_eq!(
            t,
            vec!["Area has increased monster variety", "#% more Monster Life", "Area contains a Mirage", "#% increased Magic Monsters",],
            "usage text isn't a mod; Unscalable Value is cut off"
        );
        assert_eq!(map.mods[1].ranges, vec![(40.0, 49.0)]);

        let way = parse(include_str!("../dev/waystone-poe2.txt")).unwrap();
        assert!(way.is_map() && way.is_waystone(), "the map check covers PoE 2 waystones too");
        let info = way.map.clone().unwrap();
        assert_eq!(info.tier, Some(15));
        assert_eq!(info.bonuses, vec![b("Item Rarity", 51), b("Pack Size", 18), b("Monster Rarity", 37), b("Waystone Drop Chance", 115)]);
        assert_eq!(way.mods.len(), 9, "{:?}", way.mods);
        assert!(way.corrupted);
        let fatigue = way.mods.iter().find(|m| m.template.contains("Cooldown Recovery")).unwrap();
        assert_eq!(fatigue.ranges, vec![(25.0, 30.0)], "a range listed high to low is put in order");

        assert!(!parse(RING).unwrap().is_map());
    }

    #[test]
    fn a_blighted_maps_name_says_its_blight_and_its_base() {
        let name_parts = |text: &str| {
            let map = parse(text).unwrap();
            let info = map.map.unwrap();
            (map.base, info.tier, info.blight)
        };
        assert_eq!(name_parts(include_str!("../dev/map-blighted-rare.txt")), ("Map (Tier 12)".into(), Some(12), Some(Blight::Blighted)));
        assert_eq!(name_parts(include_str!("../dev/map-blight-ravaged.txt")), ("Map (Tier 16)".into(), Some(16), Some(Blight::Ravaged)));
        // Written: a magic map's one name line, with the blight among its affixes.
        let magic = "Item Class: Maps\nRarity: Magic\nFecund Blighted Map (Tier 16) of Toughness\n--------\nItem Level: 83\n";
        assert_eq!(name_parts(magic), ("Fecund Map (Tier 16) of Toughness".into(), Some(16), Some(Blight::Blighted)));
        assert_eq!(name_parts(include_str!("../dev/map.txt")).2, None);
    }

    #[test]
    fn a_maps_area_its_usage_line_and_a_price_note_are_neither_bonuses_nor_mods() {
        // Copied with the trade site's copy button: "Map Area: Desert Spring" among the bonuses,
        // the usage line with a space after it, and a seller's "Note: ~b/o 2 chaos" at the end.
        let map = parse(include_str!("../dev/map-blighted-rare.txt")).unwrap();
        let bonuses = map.map.unwrap().bonuses;
        assert_eq!(bonuses, [("Atlas Drops".to_string(), 68), ("Item Rarity".to_string(), 40), ("Monster Pack Size".to_string(), 26)]);
        let texts: Vec<&str> = map.mods.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts.last(), Some(&"Monsters Blind on Hit"));
        assert!(!texts.iter().any(|t| t.starts_with("Map Area") || t.starts_with("Note") || t.starts_with("Travel")));
    }

    #[test]
    fn a_range_that_crosses_zero_is_read() {
        // "3(10--10)% reduced": the roll can go from 10% reduced to 10% increased.
        let tablet = parse(include_str!("../dev/tablet-poe2.txt")).unwrap();
        let fog = tablet.mods.iter().find(|m| m.text.contains("Deliriousness")).unwrap();
        assert_eq!(fog.template, "Delirium Fog in Map applies #% reduced Deliriousness to Players");
        assert_eq!((&fog.values, &fog.ranges), (&vec![3.0], &vec![(-10.0, 10.0)]));
    }

    #[test]
    fn exceptional_gear_is_its_base() {
        let shield = parse(include_str!("../dev/exceptional-poe2.txt")).unwrap();
        assert_eq!(shield.base, "Sekheman Crest Shield");
    }

    #[test]
    fn exceptional_gear_says_what_makes_it_exceptional() {
        let shield = parse(include_str!("../dev/exceptional-poe2.txt")).unwrap();
        assert_eq!(shield.exceptional, Some(Exceptional::Quality), "Quality: +21%");
        let robe = parse(include_str!("../dev/exceptional-sockets-poe2.txt")).unwrap();
        assert_eq!(robe.exceptional, Some(Exceptional::Sockets), "no quality, so its sockets");
        let at_20 = parse(&include_str!("../dev/exceptional-poe2.txt").replace("+21%", "+20%")).unwrap();
        assert_eq!(at_20.exceptional, Some(Exceptional::Sockets), "20% is still normal quality");
        let plain = parse(include_str!("../dev/sceptre-poe2.txt")).unwrap();
        assert_eq!(plain.exceptional, None);
    }

    #[test]
    fn exceptional_currency_keeps_its_name() {
        let ember =
            parse("Item Class: Stackable Currency\nRarity: Currency\nExceptional Eldritch Ember\n--------\nStack Size: 1/10\n").unwrap();
        assert_eq!(ember.base, "Exceptional Eldritch Ember");
        assert_eq!(ember.exceptional, None);
    }

    #[test]
    fn lines_under_an_implicit_header_are_implicit() {
        // PoE 2's tablets list their implicit under a header, without "(implicit)" after it.
        let tablet = parse(include_str!("../dev/tablet-breach-poe2.txt")).unwrap();
        let implicits: Vec<&str> = tablet.mods.iter().filter(|m| m.kind == ModKind::Implicit).map(|m| m.template.as_str()).collect();
        assert_eq!(implicits, ["Adds an Otherworldy Breach to a Map", "# uses remaining"]);
    }

    #[test]
    fn parses_magic_rare_and_corrupted_waystones() {
        let templates = |item: &Item| item.mods.iter().map(|m| m.template.clone()).collect::<Vec<_>>();
        let corrupted = parse(include_str!("../dev/waystone-corrupted-poe2.txt")).unwrap();
        let bonuses = corrupted.map.clone().unwrap().bonuses;
        assert!(bonuses.contains(&("Monster Effectiveness".to_string(), 13)), "{bonuses:?}");
        assert_eq!(corrupted.mods.len(), 7);

        let rare = parse(include_str!("../dev/waystone-rare-poe2.txt")).unwrap();
        assert!(!rare.corrupted);
        let rare_mods = templates(&rare);
        assert!(rare_mods.iter().any(|t| t == "Area has patches of Shocked Ground"), "Unscalable Value is cut off: {rare_mods:?}");
        assert!(rare_mods.iter().any(|t| t == "Monsters are Armoured"), "{rare_mods:?}");
        assert_eq!(rare_mods.len(), 6);

        let magic = parse(include_str!("../dev/waystone-magic-poe2.txt")).unwrap();
        assert_eq!(
            (magic.rarity, magic.map.as_ref().and_then(|m| m.tier)),
            (Rarity::Magic, Some(15)),
            "the tier is in a magic waystone's name"
        );
        assert_eq!(templates(&magic), ["Monsters have #% increased Stun Buildup", "Players are periodically Cursed with Enfeeble"]);
        assert!(magic.is_map());
    }

    #[test]
    fn strips_poe2_markup() {
        let m = parse_mod("[Allies|Allies] in your [Presence] deal 74(70-80)% increased Damage", ModKind::Explicit);
        assert_eq!(m.template, "Allies in your Presence deal #% increased Damage");
        assert_eq!(m.values, vec![74.0]);
    }

    #[test]
    fn parses_weapon_numbers() {
        let it = parse(include_str!("../dev/axe.txt")).unwrap();
        let w = it.weapon.expect("weapon stats");
        assert_eq!((w.phys, w.ele, w.aps, w.crit), (160.0, 30.0, 1.32, 5.0));
        assert_eq!(it.quality, Some(8));
        assert_eq!(it.item_level, Some(81));
    }

    #[test]
    fn windows_line_endings_read_the_same() {
        let text = include_str!("../dev/boots.txt");
        let (unix, windows) = (parse(text).unwrap(), parse(&text.replace('\n', "\r\n")).unwrap());
        let mod_texts = |item: &Item| item.mods.iter().map(|m| m.text.clone()).collect::<Vec<_>>();
        assert_eq!(mod_texts(&windows), mod_texts(&unix), "no \\r left on a line");
        assert_eq!((windows.name, windows.base, windows.item_level), (unix.name, unix.base, unix.item_level));
    }

    #[test]
    fn text_that_isnt_an_item_parses_to_nothing() {
        for text in ["", "   ", "hello there", "Item Class: Boots\nRarity: Rare", "Rarity: Rare\n--------\nItem Level: 80"] {
            assert!(parse(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn an_unknown_rarity_is_other() {
        let item = parse("Item Class: Relics\nRarity: Sanctified\nUrn Relic\n--------\nItem Level: 60").unwrap();
        assert_eq!((item.rarity, item.base.as_str()), (Rarity::Other, "Urn Relic"));
    }

    #[test]
    fn parses_every_dev_sample() {
        for (name, text) in [
            ("axe", include_str!("../dev/axe.txt")),
            ("boots", include_str!("../dev/boots.txt")),
            ("boots-poe2", include_str!("../dev/boots-poe2.txt")),
            ("sceptre-poe2", include_str!("../dev/sceptre-poe2.txt")),
            ("divine", include_str!("../dev/divine.txt")),
            ("unique", include_str!("../dev/unique.txt")),
            ("sixlink", include_str!("../dev/sixlink.txt")),
            ("influenced", include_str!("../dev/influenced.txt")),
            ("cluster", include_str!("../dev/cluster.txt")),
            ("runes-poe2", include_str!("../dev/runes-poe2.txt")),
            ("chaos-poe2", include_str!("../dev/chaos-poe2.txt")),
            ("ring", include_str!("../dev/ring.txt")),
            ("ring-poe2", include_str!("../dev/ring-poe2.txt")),
            ("map", include_str!("../dev/map.txt")),
            ("waystone-poe2", include_str!("../dev/waystone-poe2.txt")),
            ("waystone-corrupted-poe2", include_str!("../dev/waystone-corrupted-poe2.txt")),
            ("waystone-rare-poe2", include_str!("../dev/waystone-rare-poe2.txt")),
            ("waystone-magic-poe2", include_str!("../dev/waystone-magic-poe2.txt")),
        ] {
            let it = parse(text).unwrap_or_else(|| panic!("{name} doesn't parse"));
            assert!(!it.base.is_empty(), "{name} has no base");
        }
        let boots2 = parse(include_str!("../dev/boots-poe2.txt")).unwrap();
        assert_eq!(boots2.base, "Dragonscale Boots");
        assert_eq!(boots2.mods.len(), 3);
        assert_eq!(parse(include_str!("../dev/chaos-poe2.txt")).unwrap().rarity, Rarity::Currency);
    }

    #[test]
    fn parses_sockets_and_links() {
        let six = parse(include_str!("../dev/sixlink.txt")).unwrap();
        assert_eq!((six.socket_count(), six.max_links()), (6, 6));
        let split = parse("Item Class: Gloves\nRarity: Rare\nX\nY Gloves\n--------\nSockets: R-G B-B \n").unwrap();
        assert_eq!((split.socket_count(), split.max_links()), (4, 2));
        let runes = parse(include_str!("../dev/runes-poe2.txt")).unwrap();
        assert_eq!(runes.socket_count(), 2);
        assert_eq!(runes.mods.iter().filter(|m| m.kind == ModKind::Rune).count(), 2, "socketed runes are mods");
        assert_eq!(parse(include_str!("../dev/boots.txt")).unwrap().sockets, None);
    }

    #[test]
    fn parses_influences_and_special_items() {
        let ring = parse(include_str!("../dev/influenced.txt")).unwrap();
        assert_eq!(ring.influences, vec!["hunter", "redeemer"]);
        assert_eq!(ring.flags, vec!["veiled", "fractured_item"]);
        assert!(ring.mods.iter().all(|m| !m.text.starts_with("Veiled") && !m.text.ends_with(" Item")));
        assert_eq!(ring.mods.iter().filter(|m| m.kind == ModKind::Fractured).count(), 1);
        let synth = parse("Item Class: Rings\nRarity: Rare\nX\nSynthesised Opal Ring\n--------\nSynthesised Item\nSearing Exarch Item\nEater of Worlds Item\n").unwrap();
        assert_eq!(synth.base, "Opal Ring");
        assert_eq!(synth.flags, vec!["synthesised_item", "searing_item", "tangled_item"]);
    }

    #[test]
    fn rejects_non_item_text() {
        assert!(parse("hello world").is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn parses_gem_and_currency() {
        let gem = parse("Item Class: Skill Gems\nRarity: Gem\nVaal Grace\n--------\nLevel: 20 (Max)\nQuality: +20% (augmented)\n--------\nRequirements:\nLevel: 70\n").unwrap();
        assert_eq!(gem.gem_level, Some(20));
        assert_eq!(gem.quality, Some(20));
        let cur = parse("Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1,234/20\n").unwrap();
        assert_eq!(cur.base, "Divine Orb");
        assert_eq!(cur.stack_size, Some(1234));
    }
}

//! The search a price check starts with: which filters an item gets and which of them start on,
//! from the item, the trade site's data for its game and the player's trade settings. No I/O:
//! `prepare` loads the data and calls `default_search`.

use super::bounds::Bounds;
use super::game_data::GameData;
use super::spread::Spread;
use super::stat_match::{StatMatch, mod_stats};
use super::stat_scope::stat_for;
use super::{Filter, FilterId, ItemFilter, RaritySearch, Spec, StateSearch};
use crate::config::{Config, Game, TradeConfig};
use crate::item::{Blight, CURRENCY_QUALITY, Exceptional, Item, Mod, ModKind, Rarity, ranges_text, roll_range, values_text};
use crate::pseudo;
use std::borrow::Cow;

/// The default search for `item`, with `data` for its game and the trade settings in `cfg`.
pub fn default_search(item: &Item, data: &GameData, cfg: &Config) -> Spec {
    let game = cfg.game;
    let mut filters = [
        property_filters(item, cfg.trade.stat_tolerance),
        weapon_filters(item, cfg.trade.stat_tolerance),
        level_filters(item),
        quality_filter(item).into_iter().collect(),
        socket_filters(item, game),
        influence_filters(item, game, data),
        map_tier_filter(item).into_iter().collect(),
        map_bonus_filters(item, game, cfg.trade.stat_tolerance),
        blight_filter(item).into_iter().collect(),
        flag_filters(item, game),
    ]
    .concat();
    let mut stats = stat_filters(item, game, data, &cfg.trade);
    enable_stats(&mut stats, item);
    let totals = known_totals(item, game, data);
    for total in totals.iter().filter(|t| replaces_its_mods(item, t)) {
        // The mods stay listed, off, for an exact search.
        stats.iter_mut().filter(|s| total.covers(&s.of)).for_each(|s| s.filter.enabled = false);
    }
    filters.extend(totals.iter().map(|t| {
        let roll = Spread::Roll { value: t.value, tier_min: None, capped: !cfg.trade.min_only };
        spread_filter(FilterId::from(t.pseudo.id), t.label(), "pseudo", replaces_its_mods(item, t), roll, cfg.trade.stat_tolerance)
    }));
    filters.extend(stats.into_iter().map(|s| s.filter));

    let category = item_category(item);
    let search_rarity = RaritySearch::of(item.rarity);
    Spec {
        game,
        league: cfg.league().to_string(),
        status: cfg.trade.status,
        name: (item.rarity == Rarity::Unique).then(|| item.name.clone()).flatten(),
        // A map's base is only its tier, which the map tier filter covers.
        base: if item.map.is_some() { None } else { resolve_base(item, data).map(|base| data.item_type(&base)) },
        // Rares are about their mods, not the exact base: search the whole category by
        // default (like Awakened PoE Trade); exact base stays one click away. Maps always
        // search their category.
        use_base: item.map.is_none() && !(item.rarity == Rarity::Rare && category.is_some()),
        category: category.map(str::to_string),
        corrupted: item.corrupted,
        // A corrupted unique or gem is priced apart from a clean one; for anything else it
        // rarely matters, so either is searched until you pick one.
        search_corrupted: if matches!(item.rarity, Rarity::Unique | Rarity::Gem) {
            StateSearch::matching(item.corrupted)
        } else {
            StateSearch::Any
        },
        search_rarity,
        // An unidentified item is priced apart from an identified one, its rolls still a gamble:
        // search the ones in the same state. Currency, gems and divination cards, which have no
        // rarity to search, are never unidentified.
        search_identified: search_rarity.map(|_| StateSearch::matching(!item.unidentified)),
        class: item.class.clone(),
        item_level: item.item_level,
        filters,
        suggest_price: !matches!(item.rarity, Rarity::Currency | Rarity::DivinationCard | Rarity::Gem),
        stat_tolerance: cfg.trade.stat_tolerance,
        widened: false,
    }
}

fn filter(id: FilterId, label: String, tag: &str, enabled: bool, bounds: Bounds) -> Filter {
    let Bounds { min, max, comparison } = bounds;
    Filter { id, label, tag: tag.into(), enabled, min, max, tier: None, range: None, roll: None, comparison, spread: None }
}

/// A filter whose bounds are spread around the item's value, which Widen spreads further.
fn spread_filter(id: FilterId, label: String, tag: &str, enabled: bool, spread: Spread, tolerance: u32) -> Filter {
    Filter { spread: Some(spread), ..filter(id, label, tag, enabled, spread.bounds(tolerance)) }
}

/// The item's defences, block and Spirit. Armour, evasion and energy shield are searched at 20%
/// quality.
fn property_filters(item: &Item, tolerance: u32) -> Vec<Filter> {
    item.props
        .iter()
        .map(|&(key, value)| {
            let name = PROP_LABELS.iter().find(|(k, _)| *k == key).map_or(key, |(_, label)| *label);
            let at_20 = match key {
                "ar" => at_q20(item, value, local_increase(item, "Armour")),
                "ev" => at_q20(item, value, local_increase(item, "Evasion")),
                "es" => at_q20(item, value, local_increase(item, "Energy Shield")),
                _ => value,
            };
            let label = q20_label(name, value, at_20);
            spread_filter(ItemFilter::Property.id(key), label, "property", false, Spread::Measure(at_20), tolerance)
        })
        .collect()
}

/// A weapon's damage per second, physical at 20% quality, and its speed and critical chance.
fn weapon_filters(item: &Item, tolerance: u32) -> Vec<Filter> {
    let Some(w) = item.weapon.as_ref().filter(|w| w.aps > 0.0) else { return Vec::new() };
    let pdps_raw = (w.phys * w.aps).round();
    let pdps = (at_q20(item, w.phys, local_increase(item, "Physical Damage")) * w.aps).round();
    let edps = (w.ele * w.aps).round();
    let cdps = (w.chaos * w.aps).round();
    let dps = pdps + edps + cdps;
    let measure = |key, label, enabled, value| {
        spread_filter(ItemFilter::Property.id(key), label, "weapon", enabled, Spread::Measure(value), tolerance)
    };
    let mut filters = Vec::new();
    if w.phys > 0.0 {
        filters.push(measure("pdps", q20_label("Physical DPS", pdps_raw, pdps), true, pdps));
    }
    if w.ele > 0.0 {
        filters.push(measure("edps", format!("Elemental DPS: {edps}"), edps > pdps, edps));
    }
    filters.push(measure("dps", format!("Total DPS: {dps}"), false, dps));
    filters.push(measure("aps", format!("Attacks per Second: {:.2}", w.aps), false, w.aps));
    if w.crit > 0.0 {
        filters.push(measure("crit", format!("Critical Chance: {:.2}%", w.crit), false, w.crit));
    }
    filters
}

/// A gem's level, and the item level of anything but gems and currency.
fn level_filters(item: &Item) -> Vec<Filter> {
    let mut filters = Vec::new();
    if let Some(l) = item.gem_level {
        filters.push(filter(ItemFilter::Misc.id("gem_level"), format!("Gem Level: {l}"), "property", true, Bounds::at_least(l as f64)));
    }
    if let (Some(l), false) = (item.item_level, matches!(item.rarity, Rarity::Gem | Rarity::Currency)) {
        filters.push(filter(ItemFilter::Misc.id("ilvl"), format!("Item Level: {l}"), "property", false, Bounds::at_least(l as f64)));
    }
    filters
}

/// The quality of anything that shows it. It starts on for a gem, whose quality is part of what it
/// is, and for anything else only past what currency gives: up to there, a listing with less
/// quality may be the same item a few currencies later (and defences and damage are compared at
/// 20% already).
fn quality_filter(item: &Item) -> Option<Filter> {
    item.quality.map(|q| {
        let enabled = item.rarity == Rarity::Gem || q > CURRENCY_QUALITY;
        filter(ItemFilter::Misc.id("quality"), format!("Quality: {q}%"), "property", enabled, Bounds::at_least(q as f64))
    })
}

/// Sockets: links set a PoE 1 item's price (5- and 6-links); PoE 2 has rune sockets instead.
fn socket_filters(item: &Item, game: Game) -> Vec<Filter> {
    match (game, item.socket_count()) {
        (_, 0) => Vec::new(),
        (Game::Poe1, n) => {
            let links = item.max_links();
            let mut filters = Vec::new();
            if links >= 2 {
                filters.push(filter(
                    ItemFilter::Socket.id("links"),
                    format!("Links: {links}"),
                    "socket",
                    links >= 5,
                    Bounds::at_least(links as f64),
                ));
            }
            filters.push(filter(ItemFilter::Socket.id("sockets"), format!("Sockets: {n}"), "socket", false, Bounds::at_least(n as f64)));
            filters
        }
        (Game::Poe2, n) => {
            // Extra sockets set the price of a normal exceptional item, which is only its base; a
            // magic or rare one sells for its mods.
            let enabled = item.rarity == Rarity::Normal && item.exceptional == Some(Exceptional::Sockets);
            vec![filter(
                ItemFilter::Property.id("rune_sockets"),
                format!("Rune Sockets: {n}"),
                "socket",
                enabled,
                Bounds::at_least(n as f64),
            )]
        }
    }
}

/// PoE 1 influences, which are pseudo stats on the trade site.
fn influence_filters(item: &Item, game: Game, data: &GameData) -> Vec<Filter> {
    if game != Game::Poe1 {
        return Vec::new();
    }
    let unique = item.rarity == Rarity::Unique;
    item.influences
        .iter()
        .filter_map(|influence| {
            let id = format!("pseudo.pseudo_has_{influence}_influence");
            if !data.knows(&id) {
                log::info!("no trade stat {id}");
                return None;
            }
            let mut name = influence.to_string();
            name[..1].make_ascii_uppercase();
            Some(filter(FilterId::from(id), format!("{name} influence"), "influence", !unique, Bounds::ANY))
        })
        .collect()
}

/// Maps and waystones are priced by tier: their base ("Map (Tier 12)") names nothing else.
fn map_tier_filter(item: &Item) -> Option<Filter> {
    let tier = item.map.as_ref()?.tier?;
    let what = if item.is_waystone() { "Waystone" } else { "Map" };
    Some(filter(ItemFilter::Map.id("map_tier"), format!("{what} Tier: {tier}"), "property", true, Bounds::exactly(tier as f64)))
}

/// A map's or waystone's area bonuses, as high as its own or higher. The ones a juiced map is
/// bought for start on.
fn map_bonus_filters(item: &Item, game: Game, tolerance: u32) -> Vec<Filter> {
    let Some(map) = item.map.as_ref() else { return Vec::new() };
    map.bonuses
        .iter()
        .filter_map(|(label, value)| {
            let bonus = map_bonuses(game).iter().find(|bonus| bonus.label == label)?;
            let value = *value as f64;
            Some(spread_filter(
                ItemFilter::Map.id(bonus.key),
                format!("{label}: +{value}%"),
                "property",
                bonus.starts_on,
                Spread::Measure(value),
                tolerance,
            ))
        })
        .collect()
}

/// A map or waystone bonus line the trade site filters on.
struct MapBonus {
    /// As the map writes it: "Item Rarity" in "Item Rarity: +51%".
    label: &'static str,
    /// Its `map_filters` key.
    key: &'static str,
    /// Whether its filter starts on.
    starts_on: bool,
}

/// A game's map bonuses: a PoE 1 map's, whose item quantity and rarity start on, or a PoE 2
/// waystone's, whose item rarity and pack size do.
fn map_bonuses(game: Game) -> &'static [MapBonus] {
    match game {
        Game::Poe1 => &[
            MapBonus { label: "Item Quantity", key: "map_iiq", starts_on: true },
            MapBonus { label: "Item Rarity", key: "map_iir", starts_on: true },
            MapBonus { label: "Monster Pack Size", key: "map_packsize", starts_on: false },
            MapBonus { label: "Atlas Drops", key: "map_bonus", starts_on: false },
        ],
        Game::Poe2 => &[
            MapBonus { label: "Item Rarity", key: "map_iir", starts_on: true },
            MapBonus { label: "Pack Size", key: "map_packsize", starts_on: true },
            MapBonus { label: "Monster Rarity", key: "map_rare_monsters", starts_on: false },
            // The trade site's "Monster Effectiveness" filter, under an older name.
            MapBonus { label: "Monster Effectiveness", key: "map_magic_monsters", starts_on: false },
            MapBonus { label: "Waystone Drop Chance", key: "map_bonus", starts_on: false },
        ],
    }
}

/// A blighted map is priced apart from a plain one of its tier.
fn blight_filter(item: &Item) -> Option<Filter> {
    let (key, label) = match item.map.as_ref()?.blight? {
        Blight::Blighted => ("map_blighted", "Blighted Map"),
        Blight::Ravaged => ("map_uberblighted", "Blight-ravaged Map"),
    };
    Some(filter(ItemFilter::Map.id(key), label.into(), "property", true, Bounds::ANY))
}

/// The special-item flags the game's trade site can search; on unless the item is unique, or the
/// flag is a veiled mod.
fn flag_filters(item: &Item, game: Game) -> Vec<Filter> {
    let unique = item.rarity == Rarity::Unique;
    item.flags
        .iter()
        .filter(|flag| flag_supported(game, flag))
        .map(|&flag| {
            let label = FLAG_LABELS.iter().find(|(k, _)| *k == flag).map_or(flag, |(_, label)| *label);
            filter(ItemFilter::Flag.id(flag), label.into(), "property", !unique && flag != "veiled", Bounds::ANY)
        })
        .collect()
}

/// A stat filter and the mod it's for, so the rules that switch filters on and off can go by
/// the mod.
struct StatFilter<'a> {
    filter: Filter,
    of: Cow<'a, Mod>,
}

/// A filter for each of the item's mods the trade site has a stat for.
fn stat_filters<'a>(item: &'a Item, game: Game, data: &GameData, trade: &TradeConfig) -> Vec<StatFilter<'a>> {
    mod_stats(&item.mods, game, data)
        .into_iter()
        .filter_map(|(m, found)| {
            let Some(found) = found else {
                log::info!("no trade stat for {} mod: {:?}", m.kind.name(), m.template);
                return None;
            };
            Some(StatFilter { filter: stat_filter(item, &m, &found, trade), of: m })
        })
        .collect()
}

/// The filter for the item's mod `m`, the stats `found` for it, around its roll.
fn stat_filter(item: &Item, m: &Mod, found: &StatMatch, trade: &TradeConfig) -> Filter {
    let id = stat_for(found.ids, item);
    let sign = found.sign();
    let values: Vec<f64> = found.rolls.iter().map(|v| v * sign).collect();
    let ranges: Vec<(f64, f64)> = m.ranges.iter().map(|&(low, high)| roll_range(low * sign, high * sign)).collect();
    let average = |values: &mut dyn Iterator<Item = f64>, n: usize| values.sum::<f64>() / n as f64;
    // With "minimum from tier", a ranged roll's minimum is the bottom of its tier's range.
    let tier_min = (trade.min_from_tier && !found.by_text && ranges.len() == values.len() && !ranges.is_empty())
        .then(|| average(&mut ranges.iter().map(|r| r.0), ranges.len()).floor());
    let important = IMPORTANT.iter().any(|k| m.template.contains(k));
    let (id, label, kind) = (FilterId::from(id), m.text.clone(), m.kind.name());
    // A mod with no number, or searched by its text, has no roll to spread.
    let mut stat = if values.is_empty() || found.by_text {
        filter(id, label, kind, important, Bounds::ANY)
    } else {
        let roll = Spread::Roll { value: average(&mut values.iter().copied(), values.len()), tier_min, capped: !trade.min_only };
        spread_filter(id, label, kind, important, roll, trade.stat_tolerance)
    };
    stat.tier = m.tier;
    // The range and roll as the item writes them, next to its text; min and max are the stat's.
    stat.range = (!m.ranges.is_empty()).then(|| ranges_text(&m.ranges));
    if !found.by_text {
        stat.roll = Some(values_text(&found.rolls));
    }
    stat
}

/// Which stat filters start on, beyond the important ones: all of them when there are few, and a
/// cluster jewel's enchant (passive count and type) and notables, which it's priced by. None on
/// a unique, which is searched by name; its stats are there to check rolls. Nor a weapon's
/// granted skill, which comes with its base at a level its item level sets.
fn enable_stats(stats: &mut [StatFilter], item: &Item) {
    let is_granted_skill = |s: &StatFilter| s.of.kind == ModKind::Skill;
    if stats.iter().filter(|s| !is_granted_skill(s)).count() <= 3 {
        stats.iter_mut().for_each(|s| s.filter.enabled = true);
    }
    if item_category(item) == Some("jewel.cluster") {
        for s in stats.iter_mut() {
            if s.of.kind == ModKind::Enchant || s.of.text.starts_with("1 Added Passive Skill is ") {
                s.filter.enabled = true;
            }
        }
    }
    for s in stats.iter_mut().filter(|s| item.rarity == Rarity::Unique || is_granted_skill(s)) {
        s.filter.enabled = false;
    }
}

/// Totals over related mods that the trade site has a pseudo stat for.
fn known_totals(item: &Item, game: Game, data: &GameData) -> Vec<pseudo::Total> {
    pseudo::totals(game, &item.mods, item.has_local_props)
        .into_iter()
        .filter(|total| {
            let known = data.stats("pseudo", total.pseudo.text).is_some_and(|ids| ids.iter().any(|(id, _)| id == total.pseudo.id));
            if !known {
                log::info!("no {} trade stat {}", game.short(), total.pseudo.id);
            }
            known
        })
        .collect()
}

/// Whether `total` is searched instead of the mods it adds up: on armour and jewellery, the
/// elemental resistance and life totals, unless the item is unique.
fn replaces_its_mods(item: &Item, total: &pseudo::Total) -> bool {
    let gear = item_category(item).is_some_and(|c| c.starts_with("armour.") || c.starts_with("accessory."));
    gear && item.rarity != Rarity::Unique
        && matches!(total.pseudo.id, "pseudo.pseudo_total_elemental_resistance" | "pseudo.pseudo_total_life")
}

/// What the trade site compares armour, evasion, energy shield and physical damage at: `value`
/// at 20% quality, with `increased`% from the item's local mods. A corrupted item can't be
/// given quality, so it's searched as it is.
fn at_q20(item: &Item, value: f64, increased: f64) -> f64 {
    let quality = item.quality.unwrap_or(0) as f64;
    if !item.corrupted && quality < 20.0 { (value * (120.0 + increased) / (100.0 + quality + increased)).round() } else { value.round() }
}

/// The item's local "#% increased" mods of `what` added up ("Armour", "Physical Damage").
fn local_increase(item: &Item, what: &str) -> f64 {
    item.mods
        .iter()
        .filter(|m| m.template.starts_with("#% increased ") && !m.template.contains("maximum"))
        .filter(|m| m.template.contains(what))
        .filter_map(|m| m.values.first())
        .sum()
}

/// A property's label, with its value at 20% quality where that differs.
fn q20_label(name: &str, value: f64, at_20: f64) -> String {
    if at_20 != value.round() { format!("{name}: {value} (Q20: {at_20})") } else { format!("{name}: {value}") }
}

/// Mods worth enabling by default (APT-style heuristic); everything else starts unchecked.
const IMPORTANT: &[&str] = &[
    "Resistance",
    "maximum Life",
    "Movement Speed",
    "all Attributes",
    "Spirit",
    "Level of all",
    "maximum Energy Shield",
    "Critical",
    "increased Physical Damage",
    "Attack Speed",
    "Cast Speed",
    "Allies in your Presence",
];

const PROP_LABELS: &[(&str, &str)] =
    &[("ar", "Armour"), ("ev", "Evasion Rating"), ("es", "Energy Shield"), ("ward", "Ward"), ("block", "Block"), ("spirit", "Spirit")];

/// Trade-site category for an "Item Class:" value (same ids on both trade sites; game-only
/// classes simply never appear in the other game's item text).
fn category(class: &str) -> Option<&'static str> {
    Some(match class {
        "Boots" => "armour.boots",
        "Gloves" => "armour.gloves",
        "Helmets" => "armour.helmet",
        "Body Armours" => "armour.chest",
        "Shields" => "armour.shield",
        "Quivers" => "armour.quiver",
        "Foci" => "armour.focus",
        "Bucklers" => "armour.buckler",
        "Rings" => "accessory.ring",
        "Amulets" => "accessory.amulet",
        "Belts" => "accessory.belt",
        "Claws" => "weapon.claw",
        "Daggers" => "weapon.dagger",
        "Rune Daggers" => "weapon.runedagger",
        "One Hand Swords" => "weapon.onesword",
        "Thrusting One Hand Swords" => "weapon.rapier",
        "One Hand Axes" => "weapon.oneaxe",
        "One Hand Maces" => "weapon.onemace",
        "Sceptres" => "weapon.sceptre",
        "Spears" => "weapon.spear",
        "Flails" => "weapon.flail",
        "Two Hand Swords" => "weapon.twosword",
        "Two Hand Axes" => "weapon.twoaxe",
        "Two Hand Maces" => "weapon.twomace",
        "Warstaves" | "Quarterstaves" => "weapon.warstaff",
        "Staves" => "weapon.staff",
        "Bows" => "weapon.bow",
        "Crossbows" => "weapon.crossbow",
        "Wands" => "weapon.wand",
        "Talismans" => "weapon.talisman",
        "Jewels" | "Abyss Jewels" => "jewel",
        "Maps" => "map",
        "Waystones" => "map.waystone",
        _ => return None,
    })
}

/// The item's base type: magic item names carry affixes ("Sapphire Ring of the Whale"), so they
/// are matched against the trade site's base list.
pub(super) fn resolve_base(item: &Item, d: &GameData) -> Option<String> {
    match item.rarity {
        Rarity::Magic => d.bases().iter().find(|b| item.base.contains(b.as_str())).cloned(),
        _ => Some(item.base.clone()),
    }
}

/// Trade category for an item: cluster jewels have their own, other items go by class.
fn item_category(item: &Item) -> Option<&'static str> {
    if item.base.ends_with("Cluster Jewel") {
        return Some("jewel.cluster");
    }
    category(&item.class)
}

/// Special-item flags each trade site can filter on (`misc_filters` yes/no options).
fn flag_supported(game: Game, key: &str) -> bool {
    match game {
        Game::Poe1 => true,
        Game::Poe2 => matches!(key, "fractured_item" | "veiled"),
    }
}

const FLAG_LABELS: &[(&str, &str)] = &[
    ("fractured_item", "Fractured item"),
    ("synthesised_item", "Synthesised item"),
    ("searing_item", "Searing Exarch item"),
    ("tangled_item", "Eater of Worlds item"),
    ("veiled", "Has a veiled mod"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ListingStatus;

    #[test]
    fn both_games_search_instant_buyouts_unless_settings_say_otherwise() {
        let data = GameData::from_replies(serde_json::json!({ "result": [] }), serde_json::json!([]));
        let search = |game, sample: &str, trade: TradeConfig| {
            default_search(&crate::item::parse(sample).unwrap(), &data, &Config { game, trade, ..Config::default() })
        };
        for (game, sample) in [(Game::Poe1, include_str!("../../dev/unique.txt")), (Game::Poe2, include_str!("../../dev/sceptre-poe2.txt"))]
        {
            assert_eq!(search(game, sample, TradeConfig::default()).status, ListingStatus::Securable, "{game:?}");
            for status in ListingStatus::ALL {
                assert_eq!(search(game, sample, TradeConfig { status, ..TradeConfig::default() }).status, status, "{game:?}");
            }
        }
    }

    /// The identified search the check of `sample`, an item text, starts with in `game`.
    fn identified_search(sample: &str, game: Game) -> Option<StateSearch> {
        let data = GameData::from_replies(serde_json::json!({ "result": [] }), serde_json::json!([]));
        default_search(&crate::item::parse(sample).unwrap(), &data, &Config { game, ..Config::default() }).search_identified
    }

    #[test]
    fn identified_items_are_searched_unless_the_item_is_unidentified() {
        for (identified, unidentified, game) in [
            (include_str!("../../dev/ring.txt"), include_str!("../../dev/ring-unidentified.txt"), Game::Poe1),
            (include_str!("../../dev/ring-poe2.txt"), include_str!("../../dev/mace-unidentified-poe2.txt"), Game::Poe2),
        ] {
            assert_eq!(identified_search(identified, game), Some(StateSearch::Yes), "{game:?}");
            assert_eq!(identified_search(unidentified, game), Some(StateSearch::No), "{game:?}");
        }
    }

    #[test]
    fn gear_maps_and_uniques_offer_the_identified_search() {
        for (sample, game) in [
            (include_str!("../../dev/boots.txt"), Game::Poe1),
            (include_str!("../../dev/unique.txt"), Game::Poe1),
            (include_str!("../../dev/cluster.txt"), Game::Poe1),
            (include_str!("../../dev/map.txt"), Game::Poe1),
            (include_str!("../../dev/waystone-rare-poe2.txt"), Game::Poe2),
        ] {
            assert_eq!(identified_search(sample, game), Some(StateSearch::Yes), "{sample}");
        }
    }

    #[test]
    fn currency_gems_and_divination_cards_are_never_unidentified() {
        let gem = "Item Class: Skill Gems\nRarity: Gem\nVaal Grace\n--------\nLevel: 20 (Max)\n";
        let card = "Item Class: Divination Cards\nRarity: Divination Card\nThe Doctor\n--------\nStack Size: 1/8\n";
        for (sample, game) in [
            (include_str!("../../dev/divine.txt"), Game::Poe1),
            (include_str!("../../dev/chaos-poe2.txt"), Game::Poe2),
            (gem, Game::Poe1),
            (card, Game::Poe1),
        ] {
            assert_eq!(identified_search(sample, game), None, "{sample}");
        }
    }

    #[test]
    fn category_table() {
        assert_eq!(category("Quarterstaves"), Some("weapon.warstaff"));
        assert_eq!(category("Boots"), Some("armour.boots"));
        assert_eq!(category("Stackable Currency"), None);
    }
}

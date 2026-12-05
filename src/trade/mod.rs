//! Official trade API client (pathofexile.com/api/trade for PoE 1, /api/trade2 for PoE 2).

mod filter_id;

pub use filter_id::{FilterId, ItemFilter};

use crate::config::{Config, Game, urlencode};
use crate::item::{Item, ModKind, Rarity};
use crate::pseudo;
use crate::ratelimit;
use crate::suggest::Asking;
use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;
use tokio::sync::OnceCell;

pub(crate) static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .expect("http client")
});

/// Static trade data per game, fetched once per run.
struct GameData {
    /// (stat group, text with `#`) -> [(stat id, is local)]
    stats: HashMap<(String, String), Vec<(String, bool)>>,
    /// Known base types, longest first (for resolving magic item names).
    bases: Vec<String>,
}

static DATA: [OnceCell<GameData>; 2] = [OnceCell::const_new(), OnceCell::const_new()];

#[derive(Debug, Clone, Serialize)]
pub struct Listing {
    pub price: String,
    pub seller: String,
    pub age: String,
    pub ilvl: Option<u64>,
    pub corrupted: bool,
    /// Listed so long ago that it's dimmed and left out of the suggested price (`suggest`).
    pub stale: bool,
    /// The price and when it was listed, for the suggestion; `None` without a price or a time.
    #[serde(skip)]
    pub asking: Option<Asking>,
}

#[derive(Debug, Clone)]
pub struct PriceResult {
    pub total: u64,
    pub listings: Vec<Listing>,
    pub url: String,
}

/// One toggleable search criterion shown in the overlay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filter {
    pub id: FilterId,
    pub label: String,
    pub tag: String,
    pub enabled: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Mod tier and possible roll range ("50–59"), shown next to stat filters from advanced
    /// item text (Ctrl+Alt+C).
    #[serde(default)]
    pub tier: Option<u32>,
    #[serde(default)]
    pub range: Option<String>,
}

/// The corrupted state a search asks for. Serialized as its [name](Self::name), which the
/// overlay shows as is ("Corrupted: any").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub enum CorruptedSearch {
    Any,
    No,
    Yes,
}

impl CorruptedSearch {
    const ALL: [Self; 3] = [Self::Any, Self::No, Self::Yes];

    /// Only items in the same state as `corrupted`.
    pub fn matching(corrupted: bool) -> Self {
        if corrupted { Self::Yes } else { Self::No }
    }

    /// The one a click on the overlay's option moves to: any → no → yes → any.
    pub fn next(self) -> Self {
        match self {
            Self::Any => Self::No,
            Self::No => Self::Yes,
            Self::Yes => Self::Any,
        }
    }

    /// The trade API's `corrupted` option, or `None` to leave the filter out.
    fn option(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::No => Some("false"),
            Self::Yes => Some("true"),
        }
    }

    /// How the overlay shows it and the spec JSON stores it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::No => "no",
            Self::Yes => "yes",
        }
    }
}

impl From<CorruptedSearch> for &'static str {
    fn from(searched: CorruptedSearch) -> Self {
        searched.name()
    }
}

impl std::str::FromStr for CorruptedSearch {
    type Err = anyhow::Error;

    fn from_str(name: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|s| s.name() == name)
            .with_context(|| format!("no corrupted search named {name:?}"))
    }
}

impl TryFrom<String> for CorruptedSearch {
    type Error = anyhow::Error;

    fn try_from(name: String) -> Result<Self> {
        name.parse()
    }
}

/// Everything needed to (re)run a search; round-trips through the overlay as JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spec {
    pub game: Game,
    pub league: String,
    pub online: bool,
    pub name: Option<String>,
    pub base: Option<String>,
    pub use_base: bool,
    /// Trade category for the item class (e.g. "armour.boots"); searched when `use_base` is off.
    pub category: Option<String>,
    /// Whether the item itself is corrupted.
    pub corrupted: bool,
    pub search_corrupted: CorruptedSearch,
    pub class: String,
    pub item_level: Option<u32>,
    pub filters: Vec<Filter>,
    /// Whether the listings say what to list the item at (`suggest`). Not for currency,
    /// divination cards and gems: they sell in stacks or by level, and poe.ninja and the bulk
    /// exchange price them already. Off in a spec without it.
    #[serde(default)]
    pub suggest_price: bool,
}

pub(crate) async fn send(req: reqwest::RequestBuilder, ua: &str) -> Result<Value> {
    crate::devcache::json(req, |req| send_live(req, ua)).await
}

/// Sends a trade API request over the network, after the rate limiter allows it (see
/// `ratelimit.rs`); every reply's limit headers feed back into the limiter.
async fn send_live(req: reqwest::RequestBuilder, ua: &str) -> Result<Value> {
    let req = req.header(reqwest::header::USER_AGENT, ua).build()?;
    let endpoint = ratelimit::endpoint(req.url().path());
    let sent = ratelimit::acquire(&endpoint).await?;
    let r = match HTTP.execute(req).await {
        Ok(r) => r,
        Err(e) => {
            // No connection: the server never saw it, so it doesn't count. (A timeout may have
            // reached it, so that stays counted.)
            if e.is_connect() {
                ratelimit::unsend(&endpoint, sent);
            }
            return Err(e.into());
        }
    };
    let status = r.status();
    if let Some(e) = ratelimit::observe(&endpoint, status.as_u16(), r.headers()) {
        return Err(e);
    }
    reply(status, &r.text().await?)
}

/// What a trade API reply says: its JSON, or for an error status the API's own message (the
/// status where it gives none). A body that isn't JSON says the API isn't answering as expected.
fn reply(status: reqwest::StatusCode, body: &str) -> Result<Value> {
    let v: Value = serde_json::from_str(body).with_context(|| format!("Unexpected response ({status}) from trade API"))?;
    if !status.is_success() {
        bail!("{}", v["error"]["message"].as_str().unwrap_or(status.as_str()));
    }
    Ok(v)
}

pub async fn leagues(game: Game, ua: &str) -> Result<Vec<String>> {
    let v = send(HTTP.get(format!("{}/data/leagues", game.api())), ua).await?;
    #[derive(Deserialize)]
    struct L {
        id: String,
        realm: Option<String>,
    }
    let ls: Vec<L> = serde_json::from_value(v["result"].clone())?;
    Ok(ls
        .into_iter()
        .filter(|l| l.realm.as_deref().is_none_or(|r| r == game.realm()))
        .map(|l| l.id)
        .collect())
}

async fn data(game: Game, ua: &str) -> Result<&'static GameData> {
    DATA[game as usize]
        .get_or_try_init(|| async {
            let (stats, items) = futures_util::try_join!(
                send(HTTP.get(format!("{}/data/stats", game.api())), ua),
                send(HTTP.get(format!("{}/data/items", game.api())), ua),
            )?;
            let mut map: HashMap<(String, String), Vec<(String, bool)>> = HashMap::new();
            for g in stats["result"].as_array().into_iter().flatten() {
                let group = g["id"].as_str().unwrap_or_default();
                for e in g["entries"].as_array().into_iter().flatten() {
                    let (Some(id), Some(text)) = (e["id"].as_str(), e["text"].as_str()) else { continue };
                    let (text, local) = match text.strip_suffix(" (Local)") {
                        Some(t) => (t, true),
                        None => (text, false),
                    };
                    map.entry((group.to_string(), text.to_string()))
                        .or_default()
                        .push((id.to_string(), local));
                }
            }
            let mut bases: Vec<String> = items["result"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|g| g["entries"].as_array().into_iter().flatten())
                .filter(|e| e.get("name").is_none())
                .filter_map(|e| e["type"].as_str().map(str::to_string))
                .collect();
            bases.sort_by_key(|b| std::cmp::Reverse(b.len()));
            bases.dedup();
            log::info!("{} trade data: {} stats, {} bases", game.short(), map.len(), bases.len());
            Ok(GameData { stats: map, bases })
        })
        .await
}

/// The texts of every mod an item can show as its own (the explicit and implicit stat groups),
/// sorted, each once: what a stash search must tell a marked mod apart from (`stash_search`).
pub async fn mod_texts(game: Game, ua: &str) -> Result<Vec<String>> {
    let d = data(game, ua).await.context("Failed to load trade data")?;
    let mut texts: Vec<String> = d
        .stats
        .keys()
        .filter(|(group, _)| group == "explicit" || group == "implicit")
        .map(|(_, text)| text.clone())
        .collect();
    texts.sort();
    texts.dedup();
    Ok(texts)
}

/// Every base type ("Temple Map", "Waystone (Tier 15)"'s "Waystone"), which item names are made of.
pub async fn base_types(game: Game, ua: &str) -> Result<Vec<String>> {
    Ok(data(game, ua).await.context("Failed to load trade data")?.bases.clone())
}

/// A listing from a fetch reply's `result` array, as of `now`. Not yet marked stale: that's decided
/// with the suggested price (`suggest`).
fn listing(r: &Value, now: DateTime<Utc>) -> Listing {
    let l = &r["listing"];
    let (amount, currency) = (l["price"]["amount"].as_f64(), l["price"]["currency"].as_str());
    let price = match (amount, currency) {
        (Some(a), Some(c)) => format!("{} {c}", (a * 100.0).round() / 100.0),
        _ => "—".into(),
    };
    let listed = l["indexed"].as_str().and_then(|t| DateTime::parse_from_rfc3339(t).ok()).map(|t| t.to_utc());
    let asking = match (amount, currency, listed) {
        (Some(amount), Some(currency), Some(listed)) => Some(Asking { amount, currency: currency.into(), listed }),
        _ => None,
    };
    Listing {
        price,
        seller: l["account"]["name"].as_str().unwrap_or_default().to_string(),
        age: listed.map(|t| age(t, now)).unwrap_or_default(),
        ilvl: r["item"]["ilvl"].as_u64(),
        corrupted: r["item"]["corrupted"].as_bool().unwrap_or(false),
        stale: false,
        asking,
    }
}

/// Mark the listings listed so long ago that they're faint and left out of the suggested price
/// (`suggest::is_stale`), as of `now`.
pub fn mark_stale(listings: &mut [Listing], now: DateTime<Utc>) {
    for listing in listings {
        listing.stale = listing.asking.as_ref().is_some_and(|a| crate::suggest::is_stale(a.listed, now));
    }
}

/// How long ago a listing was listed, as the overlay's Listed column shows it: "5m", "3h", "84d".
fn age(listed: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let mins = (now - listed).num_minutes().max(0);
    match mins {
        0..60 => format!("{mins}m"),
        60..1440 => format!("{}h", mins / 60),
        _ => format!("{}d", mins / 1440),
    }
}

/// Mods worth enabling by default (APT-style heuristic); everything else starts unchecked.
const IMPORTANT: &[&str] = &[
    "Resistance", "maximum Life", "Movement Speed", "all Attributes", "Spirit", "Level of all",
    "maximum Energy Shield", "Critical", "increased Physical Damage", "Attack Speed", "Cast Speed",
    "Allies in your Presence",
];

const PROP_LABELS: &[(&str, &str)] = &[
    ("ar", "Armour"), ("ev", "Evasion Rating"), ("es", "Energy Shield"), ("ward", "Ward"), ("block", "Block"),
];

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

/// The range a filter searches, either end open.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Bounds {
    min: Option<f64>,
    max: Option<f64>,
}

impl Bounds {
    /// Open at both ends: a yes/no filter.
    const ANY: Bounds = Bounds { min: None, max: None };

    fn at_least(min: f64) -> Bounds {
        Bounds { min: Some(min), max: None }
    }

    fn exactly(value: f64) -> Bounds {
        Bounds { min: Some(value), max: Some(value) }
    }
}

/// The range a stat filter searches around a rolled `value`: `tolerance` percent either side,
/// widened to whole numbers (74 at 10% is 66–82), and never below zero. Open for a value of zero
/// or less, which has nothing to bound.
fn span(value: f64, tolerance: u32) -> Bounds {
    if value <= 0.0 {
        return Bounds::ANY;
    }
    // Divided last, so whole percentages of whole rolls come out exact: 50 * 1.1 is
    // 55.000000000000007 and would round up to 56.
    let percent = |p: f64| value * p / 100.0;
    let t = tolerance as f64;
    Bounds { min: Some(percent(100.0 - t).floor().max(0.0)), max: Some(percent(100.0 + t).ceil()) }
}

/// The item's base type: magic item names carry affixes ("Sapphire Ring of the Whale"), so they
/// are matched against the trade site's base list.
fn resolve_base(item: &Item, d: &GameData) -> Option<String> {
    match item.rarity {
        Rarity::Magic => d.bases.iter().find(|b| item.base.contains(b.as_str())).cloned(),
        _ => Some(item.base.clone()),
    }
}

/// Base type for an item, or `None` when the trade data can't be loaded or doesn't know it.
pub async fn base_type(item: &Item, cfg: &Config) -> Option<String> {
    let d = data(cfg.game, &cfg.user_agent()).await.ok()?;
    resolve_base(item, d)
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
    ("fractured_item", "Fractured item"), ("synthesised_item", "Synthesised item"),
    ("searing_item", "Searing Exarch item"), ("tangled_item", "Eater of Worlds item"),
    ("veiled", "Has a veiled mod"),
];

/// Build the default search for an item.
pub async fn prepare(item: &Item, cfg: &Config) -> Result<Spec> {
    let d = data(cfg.game, &cfg.user_agent()).await.context("Failed to load trade data")?;
    let base = resolve_base(item, d);
    let mut filters = Vec::new();
    let f = |id: FilterId, label: String, tag: &str, enabled: bool, bounds: Bounds| Filter {
        id, label, tag: tag.into(), enabled, min: bounds.min, max: bounds.max, tier: None, range: None,
    };

    // The trade site compares armour/evasion/ES and physical DPS at 20% quality.
    let quality = item.quality.unwrap_or(0) as f64;
    let can_quality = !item.corrupted && quality < 20.0;
    let q20 = |v: f64, inc: f64| {
        if can_quality { (v * (120.0 + inc) / (100.0 + quality + inc)).round() } else { v.round() }
    };
    let local_inc = |needle: &str| -> f64 {
        item.mods
            .iter()
            .filter(|m| m.template.starts_with("#% increased ") && !m.template.contains("maximum"))
            .filter(|m| m.template.contains(needle))
            .filter_map(|m| m.values.first())
            .sum()
    };
    let qlabel = |name: &str, raw: f64, adj: f64| {
        if adj != raw.round() { format!("{name}: {raw} (Q20: {adj})") } else { format!("{name}: {raw}") }
    };

    for (key, v) in &item.props {
        let name = PROP_LABELS.iter().find(|(k, _)| k == key).map_or(*key, |(_, l)| *l);
        let adj = match *key {
            "ar" => q20(*v, local_inc("Armour")),
            "ev" => q20(*v, local_inc("Evasion")),
            "es" => q20(*v, local_inc("Energy Shield")),
            _ => *v,
        };
        filters.push(f(FilterId::Item(ItemFilter::Property, key.to_string()), qlabel(name, *v, adj), "property", false, Bounds::at_least(adj)));
    }

    if let Some(w) = item.weapon.as_ref().filter(|w| w.aps > 0.0) {
        let pdps_raw = (w.phys * w.aps).round();
        let pdps = q20(w.phys, local_inc("Physical Damage")) * w.aps;
        let pdps = pdps.round();
        let edps = (w.ele * w.aps).round();
        let cdps = (w.chaos * w.aps).round();
        let dps = pdps + edps + cdps;
        if w.phys > 0.0 {
            filters.push(f(FilterId::Item(ItemFilter::Property, "pdps".into()), qlabel("Physical DPS", pdps_raw, pdps), "weapon", true, Bounds::at_least(pdps)));
        }
        if w.ele > 0.0 {
            filters.push(f(FilterId::Item(ItemFilter::Property, "edps".into()), format!("Elemental DPS: {edps}"), "weapon", edps > pdps, Bounds::at_least(edps)));
        }
        filters.push(f(FilterId::Item(ItemFilter::Property, "dps".into()), format!("Total DPS: {dps}"), "weapon", false, Bounds::at_least(dps)));
        filters.push(f(FilterId::Item(ItemFilter::Property, "aps".into()), format!("Attacks per Second: {:.2}", w.aps), "weapon", false, Bounds::at_least(w.aps)));
        if w.crit > 0.0 {
            filters.push(f(FilterId::Item(ItemFilter::Property, "crit".into()), format!("Critical Chance: {:.2}%", w.crit), "weapon", false, Bounds::at_least(w.crit)));
        }
    }
    if let Some(l) = item.gem_level {
        filters.push(f(FilterId::Item(ItemFilter::Misc, "gem_level".into()), format!("Gem Level: {l}"), "property", true, Bounds::at_least(l as f64)));
    }
    if let (Some(q), true) = (item.quality, item.rarity == Rarity::Gem) {
        filters.push(f(FilterId::Item(ItemFilter::Misc, "quality".into()), format!("Quality: {q}%"), "property", false, Bounds::at_least(q as f64)));
    }
    if let (Some(l), false) = (item.item_level, matches!(item.rarity, Rarity::Gem | Rarity::Currency)) {
        filters.push(f(FilterId::Item(ItemFilter::Misc, "ilvl".into()), format!("Item Level: {l}"), "property", false, Bounds::at_least(l as f64)));
    }

    // Sockets: links set a PoE 1 item's price (5- and 6-links); PoE 2 has rune sockets instead.
    let unique = item.rarity == Rarity::Unique;
    match (cfg.game, item.socket_count()) {
        (_, 0) => {}
        (Game::Poe1, n) => {
            let links = item.max_links();
            if links >= 2 {
                filters.push(f(FilterId::Item(ItemFilter::Socket, "links".into()), format!("Links: {links}"), "socket", links >= 5, Bounds::at_least(links as f64)));
            }
            filters.push(f(FilterId::Item(ItemFilter::Socket, "sockets".into()), format!("Sockets: {n}"), "socket", false, Bounds::at_least(n as f64)));
        }
        (Game::Poe2, n) => {
            filters.push(f(FilterId::Item(ItemFilter::Property, "rune_sockets".into()), format!("Rune Sockets: {n}"), "socket", false, Bounds::at_least(n as f64)));
        }
    }
    // PoE 1 influences are pseudo stats on the trade site.
    if cfg.game == Game::Poe1 {
        for inf in &item.influences {
            let id = format!("pseudo.pseudo_has_{inf}_influence");
            if !d.stats.values().flatten().any(|(i, _)| *i == id) {
                log::info!("no trade stat {id}");
                continue;
            }
            let mut name = inf.to_string();
            name[..1].make_ascii_uppercase();
            filters.push(f(FilterId::from(id), format!("{name} influence"), "influence", !unique, Bounds::ANY));
        }
    }
    // Maps and waystones are priced by tier: their base ("Map (Tier 12)") names nothing else.
    if let Some(t) = item.map.as_ref().and_then(|m| m.tier) {
        let what = if item.class == "Waystones" { "Waystone" } else { "Map" };
        filters.push(f(FilterId::Item(ItemFilter::Map, "map_tier".into()), format!("{what} Tier: {t}"), "property", true, Bounds::exactly(t as f64)));
    }
    for flag in item.flags.iter().filter(|k| flag_supported(cfg.game, k)) {
        let label = FLAG_LABELS.iter().find(|(k, _)| k == flag).map_or(*flag, |(_, l)| *l);
        filters.push(f(FilterId::Item(ItemFilter::Flag, flag.to_string()), label.into(), "property", !unique && *flag != "veiled", Bounds::ANY));
    }

    let tolerance = cfg.trade.stat_tolerance;
    let mut stats = Vec::new();
    // Index into `item.mods` for each entry of `stats`.
    let mut stat_mods = Vec::new();
    for (mi, m) in item.mods.iter().enumerate() {
        // PoE 2's trade data drops the leading "+" ("# to maximum Mana"); PoE 1 keeps it, so the
        // fallback is PoE 2-only to avoid matching a different PoE 1 stat.
        let group = m.kind.trade_type().to_string();
        let ids = d.stats.get(&(group.clone(), m.template.clone())).or_else(|| {
            (cfg.game == Game::Poe2)
                .then(|| d.stats.get(&(group.clone(), m.template.replace("+#", "#"))))
                .flatten()
        });
        // Option stats are listed with their numbers ("Added Small Passive Skills grant: 12%
        // increased Fire Damage"), so match the mod's own text.
        let by_text = ids.is_none();
        let ids = ids.or_else(|| d.stats.get(&(group, m.text.clone())));
        let Some(ids) = ids else {
            log::info!("no trade stat for {} mod: {:?}", m.kind.trade_type(), m.template);
            continue;
        };
        let id = ids.iter().find(|(_, l)| *l == item.has_local_props).unwrap_or(&ids[0]).0.clone();
        // A stat matched by its full text has nothing left to compare ("1 Added Passive Skill is …").
        let avg = |v: &mut dyn Iterator<Item = f64>, n: usize| v.sum::<f64>() / n as f64;
        // With "minimum from tier", a ranged roll's minimum is the bottom of its tier's range.
        let tier_min = (cfg.trade.min_from_tier && !by_text && m.ranges.len() == m.values.len() && !m.ranges.is_empty())
            .then(|| avg(&mut m.ranges.iter().map(|r| r.0), m.ranges.len()).floor());
        let rolled = if m.values.is_empty() || by_text {
            Bounds::ANY
        } else {
            span(avg(&mut m.values.iter().copied(), m.values.len()), tolerance)
        };
        let bounds = Bounds { min: tier_min.or(rolled.min), ..rolled };
        let important = IMPORTANT.iter().any(|k| m.template.contains(k));
        let mut filter = f(FilterId::from(id), m.text.clone(), m.kind.trade_type(), important, bounds);
        filter.tier = m.tier;
        filter.range = (!m.ranges.is_empty()).then(|| {
            m.ranges.iter().map(|(lo, hi)| format!("{}–{}", num_text(*lo), num_text(*hi))).collect::<Vec<_>>().join(", ")
        });
        stats.push(filter);
        stat_mods.push(mi);
    }
    // Few mods: search them all. Uniques: search by name, stats are opt-in for roll checks.
    if stats.len() <= 3 {
        stats.iter_mut().for_each(|s| s.enabled = true);
    }
    // Cluster jewels are priced by their enchant (passive count and type) and notables.
    if item_category(item) == Some("jewel.cluster") {
        for (s, mi) in stats.iter_mut().zip(&stat_mods) {
            let m = &item.mods[*mi];
            if m.kind == ModKind::Enchant || m.text.starts_with("1 Added Passive Skill is ") {
                s.enabled = true;
            }
        }
    }
    if item.rarity == Rarity::Unique {
        stats.iter_mut().for_each(|s| s.enabled = false);
    }

    // Totals over related mods. On armour and jewellery the elemental resistance and life totals
    // replace their mods by default; the mods stay listed, unticked, for an exact search.
    let gear = item_category(item).is_some_and(|c| c.starts_with("armour.") || c.starts_with("accessory."));
    for t in pseudo::totals(cfg.game, &item.mods, item.has_local_props) {
        let known = d.stats.get(&("pseudo".to_string(), t.pseudo.text.to_string()));
        if !known.is_some_and(|ids| ids.iter().any(|(id, _)| id == t.pseudo.id)) {
            log::info!("no {} trade stat {}", cfg.game.short(), t.pseudo.id);
            continue;
        }
        let on = gear
            && item.rarity != Rarity::Unique
            && matches!(t.pseudo.id, "pseudo.pseudo_total_elemental_resistance" | "pseudo.pseudo_total_life");
        if on {
            for (s, mi) in stats.iter_mut().zip(&stat_mods) {
                if t.covers(&item.mods[*mi]) {
                    s.enabled = false;
                }
            }
        }
        filters.push(f(FilterId::from(t.pseudo.id), t.label(), "pseudo", on, span(t.value, tolerance)));
    }
    filters.extend(stats);

    Ok(Spec {
        game: cfg.game,
        league: cfg.league().to_string(),
        online: cfg.trade.status != "any",
        name: (item.rarity == Rarity::Unique).then(|| item.name.clone()).flatten(),
        // A map's base is only its tier, which the map tier filter covers.
        base: if item.map.is_some() { None } else { base },
        // Rares are about their mods, not the exact base: search the whole category by
        // default (like Awakened PoE Trade); exact base stays one click away. Maps always
        // search their category.
        use_base: item.map.is_none() && !(item.rarity == Rarity::Rare && item_category(item).is_some()),
        category: item_category(item).map(str::to_string),
        corrupted: item.corrupted,
        // A corrupted unique or gem is priced apart from a clean one; for anything else it
        // rarely matters, so either is searched until you pick one.
        search_corrupted: if matches!(item.rarity, Rarity::Unique | Rarity::Gem) {
            CorruptedSearch::matching(item.corrupted)
        } else {
            CorruptedSearch::Any
        },
        class: item.class.clone(),
        item_level: item.item_level,
        filters,
        suggest_price: !matches!(item.rarity, Rarity::Currency | Rarity::DivinationCard | Rarity::Gem),
    })
}

/// Whole numbers go out as integers: some filters (links, sockets) reject `6.0`.
/// `50` for whole numbers, `1.5` otherwise.
fn num_text(x: f64) -> String {
    if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") }
}

fn num(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 1e15 { json!(x as i64) } else { json!(x) }
}

fn range(f: &Filter) -> Value {
    let mut v = json!({});
    if let Some(m) = f.min { v["min"] = num(m) }
    if let Some(m) = f.max { v["max"] = num(m) }
    v
}

fn build_query(spec: &Spec) -> Value {
    let status = if spec.online { "online" } else { "any" };
    let mut q = json!({ "status": { "option": status } });
    if let Some(n) = &spec.name {
        q["name"] = json!(n);
    }
    if let (true, Some(b)) = (spec.use_base, &spec.base) {
        q["type"] = json!(b);
    }
    let category = spec.category.as_ref().filter(|_| !spec.use_base);

    // Filter groups differ between the two trade sites.
    let (def_group, lvl_group) = match spec.game {
        Game::Poe1 => ("armour_filters", "misc_filters"),
        Game::Poe2 => ("equipment_filters", "type_filters"),
    };
    let mut groups: serde_json::Map<String, Value> = serde_json::Map::new();
    let mut put = |group: &str, key: &str, val: Value| {
        groups.entry(group).or_insert_with(|| json!({ "filters": {} }))["filters"][key] = val;
    };
    if let Some(c) = category {
        put("type_filters", "category", json!({ "option": c }));
    }
    if let Some(corrupted) = spec.search_corrupted.option() {
        put("misc_filters", "corrupted", json!({ "option": corrupted }));
    }
    let mut stats = Vec::new();
    for f in spec.filters.iter().filter(|f| f.enabled) {
        match &f.id {
            FilterId::Item(ItemFilter::Property, k) => {
                let g = match (k.as_str(), spec.game) {
                    ("pdps" | "edps" | "dps" | "aps" | "crit", Game::Poe1) => "weapon_filters",
                    _ => def_group,
                };
                put(g, k, range(f));
            }
            FilterId::Item(ItemFilter::Misc, k) => {
                let g = if k == "gem_level" { "misc_filters" } else { lvl_group };
                put(g, k, range(f));
            }
            FilterId::Item(ItemFilter::Map, k) => put("map_filters", k, range(f)),
            FilterId::Item(ItemFilter::Socket, k) => put("socket_filters", k, range(f)),
            FilterId::Item(ItemFilter::Flag, k) => put("misc_filters", k, json!({ "option": "true" })),
            FilterId::StatOption { stat, option } => {
                let option = option.parse::<i64>().map_or_else(|_| json!(option), |n| json!(n));
                stats.push(json!({ "id": stat, "value": { "option": option } }));
            }
            FilterId::Stat(stat) => stats.push(json!({ "id": stat, "value": range(f) })),
        }
    }
    if !groups.is_empty() {
        q["filters"] = Value::Object(groups);
    }
    if !stats.is_empty() {
        q["stats"] = json!([{ "type": "and", "filters": stats }]);
    }
    json!({ "query": q, "sort": { "price": "asc" } })
}

pub async fn search(spec: &Spec, cfg: &Config) -> Result<PriceResult> {
    let ua = cfg.user_agent();
    let game = spec.game;
    let body = build_query(spec);
    log::debug!("query: {body}");

    let search_url = format!("{}/search/{}{}", game.api(), game.realm_path(), urlencode(&spec.league));
    let res = send(HTTP.post(search_url).json(&body), &ua).await?;
    let id = res["id"].as_str().context("search returned no id")?.to_string();
    let total = res["total"].as_u64().unwrap_or(0);
    log::info!("search: {total} matches");
    let hashes: Vec<&str> = res["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(cfg.trade.max_results.clamp(1, 20) as usize)
        .collect();

    let mut listings = Vec::new();
    let now = Utc::now();
    // The fetch endpoint takes at most 10 ids per request.
    for chunk in hashes.chunks(10) {
        let mut url = format!("{}/fetch/{}?query={id}", game.api(), chunk.join(","));
        if game == Game::Poe2 {
            url.push_str("&realm=poe2");
        }
        let fetched = send(HTTP.get(url), &ua).await?;
        listings.extend(fetched["result"].as_array().into_iter().flatten().map(|r| listing(r, now)));
    }
    Ok(PriceResult { total, listings, url: game.web_search(&spec.league, &id) })
}

#[cfg(test)]
mod tests {
    //! Run against `mock.rs` (always on in tests): no network, deterministic data.
    use super::*;
    use crate::item::parse;

    #[test]
    fn a_reply_is_its_json_or_the_apis_own_error_message() {
        use reqwest::StatusCode;
        assert_eq!(reply(StatusCode::OK, r#"{"id":"abc","result":[]}"#).unwrap()["id"], "abc");
        let e = reply(StatusCode::BAD_REQUEST, r#"{"error":{"code":2,"message":"Invalid query"}}"#).unwrap_err();
        assert_eq!(e.to_string(), "Invalid query");
        let e = reply(StatusCode::SERVICE_UNAVAILABLE, r#"{}"#).unwrap_err();
        assert_eq!(e.to_string(), "503", "no message of its own: the status");
        let e = reply(StatusCode::BAD_GATEWAY, "<html>Bad gateway</html>").unwrap_err();
        assert_eq!(e.to_string(), "Unexpected response (502 Bad Gateway) from trade API");
    }

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }

    fn cfg(game: Game) -> Config {
        Config { game, ..Config::default() }
    }

    fn spec_for(sample: &str, game: Game) -> Spec {
        let item = parse(sample).expect("sample parses");
        block(prepare(&item, &cfg(game))).expect("prepare")
    }

    fn filter<'a>(spec: &'a Spec, label_part: &str) -> &'a Filter {
        spec.filters
            .iter()
            .find(|f| f.label.contains(label_part))
            .unwrap_or_else(|| panic!("no filter with {label_part:?} in {:?}", spec.filters))
    }

    #[test]
    fn advanced_text_shows_tiers_and_can_set_minimum_from_tier() {
        let sample = include_str!("../../dev/sceptre-poe2.txt");
        let s = spec_for(sample, Game::Poe2);
        let dmg = filter(&s, "increased Damage");
        assert_eq!((dmg.tier, dmg.range.as_deref()), (Some(4), Some("65–74")));
        assert_eq!((dmg.min, dmg.max), (Some(59.0), Some(89.0)), "tolerance by default: 74 give or take 20%");
        assert_eq!(filter(&s, "Minion Skills").range, None, "fixed value");

        let mut c = cfg(Game::Poe2);
        c.trade.min_from_tier = true;
        let s = block(prepare(&parse(sample).unwrap(), &c)).unwrap();
        let dmg = filter(&s, "increased Damage");
        assert_eq!((dmg.min, dmg.max), (Some(65.0), Some(89.0)), "bottom of the tier's range, max as before");
        assert_eq!(filter(&s, "Minion Skills").min, Some(3.0), "no range: tolerance as before");
    }

    #[test]
    fn span_is_the_roll_give_or_take_the_tolerance_in_whole_numbers() {
        assert_eq!(span(74.0, 10), Bounds { min: Some(66.0), max: Some(82.0) });
        assert_eq!(span(5.0, 10), Bounds { min: Some(4.0), max: Some(6.0) }, "small rolls still get a span");
        assert_eq!(span(50.0, 10), Bounds { min: Some(45.0), max: Some(55.0) }, "exact products stay exact");
        assert_eq!(span(100.0, 10), Bounds { min: Some(90.0), max: Some(110.0) });
        assert_eq!(span(90.0, 30), Bounds { min: Some(63.0), max: Some(117.0) });
        assert_eq!(span(52.0, 0), Bounds { min: Some(52.0), max: Some(52.0) }, "no tolerance: the exact roll");
        assert_eq!(span(0.0, 10), Bounds::ANY);
        assert_eq!(span(-12.0, 10), Bounds::ANY, "nothing to bound");
        assert_eq!(span(10.0, 150), Bounds { min: Some(0.0), max: Some(25.0) }, "a tolerance over 100% stops at zero");
    }

    #[test]
    fn corrupted_is_searched_as_any_no_or_yes() {
        let unique = spec_for(include_str!("../../dev/unique.txt"), Game::Poe1);
        assert_eq!(unique.search_corrupted, CorruptedSearch::No, "a clean unique: clean ones only");
        let corrupted = include_str!("../../dev/unique.txt").trim_end().to_string() + "\n--------\nCorrupted\n";
        assert_eq!(spec_for(&corrupted, Game::Poe1).search_corrupted, CorruptedSearch::Yes, "a corrupted unique: corrupted ones only");
        let mut rare = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        assert_eq!(rare.search_corrupted, CorruptedSearch::Any, "rares: either");

        let option = |s: &Spec| build_query(s)["query"]["filters"]["misc_filters"]["filters"]["corrupted"]["option"].clone();
        for (searched, sent) in [(CorruptedSearch::Any, Value::Null), (CorruptedSearch::No, json!("false")), (CorruptedSearch::Yes, json!("true"))] {
            rare.search_corrupted = searched;
            assert_eq!(option(&rare), sent, "{searched:?}");
        }
    }

    #[test]
    fn corrupted_search_cycles_through_all_three_and_round_trips_as_its_label() {
        use CorruptedSearch::*;
        assert_eq!([Any.next(), No.next(), Yes.next()], [No, Yes, Any]);
        for (searched, label) in [(Any, "\"any\""), (No, "\"no\""), (Yes, "\"yes\"")] {
            assert_eq!(serde_json::to_string(&searched).unwrap(), label);
            assert_eq!(serde_json::from_str::<CorruptedSearch>(label).unwrap(), searched);
            assert_eq!(searched.name().parse::<CorruptedSearch>().unwrap(), searched);
        }
        assert!("maybe".parse::<CorruptedSearch>().is_err());
        assert!(serde_json::from_str::<CorruptedSearch>("\"Any\"").is_err(), "names are lowercase");
    }

    #[test]
    fn maps_and_waystones_search_their_category_by_tier() {
        for (sample, game, cat, label, tier) in [
            (include_str!("../../dev/map.txt"), Game::Poe1, "map", "Map Tier: 12", 12.0),
            (include_str!("../../dev/waystone-poe2.txt"), Game::Poe2, "map.waystone", "Waystone Tier: 15", 15.0),
            (include_str!("../../dev/waystone-magic-poe2.txt"), Game::Poe2, "map.waystone", "Waystone Tier: 15", 15.0),
        ] {
            let s = spec_for(sample, game);
            assert_eq!((s.base.as_deref(), s.use_base), (None, false), "{label}: the base names only the tier");
            let t = filter(&s, label);
            assert_eq!((t.enabled, t.min, t.max), (true, Some(tier), Some(tier)));
            let q = build_query(&s);
            assert_eq!(q["query"]["filters"]["type_filters"]["filters"]["category"]["option"], cat);
            assert_eq!(q["query"]["filters"]["map_filters"]["filters"]["map_tier"], json!({ "min": tier as u32, "max": tier as u32 }));
            assert!(q["query"].get("type").is_none());
        }
    }

    #[test]
    fn rare_boots_get_category_and_sensible_defaults() {
        let s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        assert_eq!(s.category.as_deref(), Some("armour.boots"));
        assert!(!s.use_base, "rares search the whole category, not the exact base");
        for on in ["total maximum Life", "total Elemental Resistance", "Movement Speed"] {
            assert!(filter(&s, on).enabled, "{on} should be enabled by default");
        }
        for off in ["+52 to maximum Life", "Cold Resistance", "Lightning Resistance", "Dexterity"] {
            assert!(!filter(&s, off).enabled, "{off} should start unchecked");
        }
        // The roll give or take the 20% default tolerance, widened to whole numbers.
        let bounds = |label| { let f = filter(&s, label); (f.min, f.max) };
        assert_eq!(bounds("+52 to maximum Life"), (Some(41.0), Some(63.0)));
        assert_eq!(bounds("total Elemental Resistance"), (Some(44.0), Some(66.0)));
    }

    fn pseudos(s: &Spec) -> Vec<(String, &str, bool)> {
        s.filters
            .iter()
            .filter(|f| f.tag == "pseudo")
            .map(|f| (f.id.to_string(), f.label.as_str(), f.enabled))
            .collect()
    }

    #[test]
    fn poe1_ring_searches_totals() {
        let s = spec_for(include_str!("../../dev/ring.txt"), Game::Poe1);
        assert_eq!(pseudos(&s), vec![
            ("pseudo.pseudo_total_elemental_resistance".to_string(), "+90% total Elemental Resistance", true),
            ("pseudo.pseudo_total_life".to_string(), "+58 total maximum Life", true),
            ("pseudo.pseudo_total_resistance".to_string(), "+107% total Resistance", false),
        ]);
        assert!(filter(&s, "Chaos Resistance").enabled, "chaos isn't part of the elemental total");
        assert!(!filter(&s, "Fire Resistance").enabled, "implicits add to the total too");
        assert!(!filter(&s, "+48 to maximum Life").enabled);
        let q = build_query(&s);
        let ids: Vec<&str> =
            q["query"]["stats"][0]["filters"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
        assert!(ids.contains(&"pseudo.pseudo_total_elemental_resistance"));
        assert!(!ids.iter().any(|id| id.ends_with("stat_mock4")), "cold resistance isn't searched on its own");
    }

    #[test]
    fn poe2_ring_searches_poe2_totals() {
        let s = spec_for(include_str!("../../dev/ring-poe2.txt"), Game::Poe2);
        assert_eq!(pseudos(&s), vec![
            ("pseudo.pseudo_total_elemental_resistance".to_string(), "+88% total Elemental Resistance", true),
            ("pseudo.pseudo_total_life".to_string(), "+61 total maximum Life", true),
            ("pseudo.pseudo_total_attributes".to_string(), "+32 total to Attributes", false),
        ]);
        assert_eq!(filter(&s, "total Elemental").min, Some(70.0));
        assert!(!filter(&s, "all Elemental Resistances").enabled);
    }

    #[test]
    fn pseudos_start_unchecked_off_armour_and_jewellery() {
        let s = spec_for(include_str!("../../dev/sceptre-poe2.txt"), Game::Poe2);
        assert_eq!(pseudos(&s), vec![("pseudo.pseudo_total_mana".to_string(), "+13 total maximum Mana", false)]);
    }

    #[test]
    fn defences_are_compared_at_20_quality() {
        let s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        let ev = s.filters.iter().find(|f| f.id == FilterId::from("prop:ev")).expect("evasion filter");
        assert_eq!(ev.label, "Evasion Rating: 260 (Q20: 312)");
        assert_eq!(ev.min, Some(312.0));
    }

    #[test]
    fn weapon_dps_filters() {
        let s = spec_for(include_str!("../../dev/axe.txt"), Game::Poe1);
        let by_id = |id: &str| s.filters.iter().find(|f| f.id == FilterId::from(id)).unwrap_or_else(|| panic!("no {id}"));
        // 120-200 phys at 1.32 APS, 8% quality and 112% increased local physical damage:
        // 211 now, 223 at 20% quality.
        assert_eq!(by_id("prop:pdps").label, "Physical DPS: 211 (Q20: 223)");
        assert!(by_id("prop:pdps").enabled);
        assert_eq!(by_id("prop:edps").min, Some(40.0));
        assert!(!by_id("prop:edps").enabled, "elemental DPS is lower than physical");
        assert_eq!(by_id("prop:dps").min, Some(263.0));
    }

    #[test]
    fn poe2_matches_stats_listed_without_plus() {
        let s = spec_for(include_str!("../../dev/sceptre-poe2.txt"), Game::Poe2);
        // The PoE 2 trade data says "# to maximum Mana"; the item says "+13 to maximum Mana".
        assert!(filter(&s, "+13 to maximum Mana").id.to_string().starts_with("explicit."));
        assert!(filter(&s, "Spirit").id.to_string().starts_with("desecrated."), "desecrated mods keep their group");
        assert!(!s.filters.iter().any(|f| f.label.contains("Onslaught")), "unknown stats are skipped");
    }

    #[test]
    fn query_filter_groups_differ_per_game() {
        let mut s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        for f in s.filters.iter_mut().filter(|f| f.id == FilterId::from("prop:ev") || f.id == FilterId::from("misc:ilvl")) {
            f.enabled = true;
        }
        let q = build_query(&s);
        let filters = &q["query"]["filters"];
        assert_eq!(filters["type_filters"]["filters"]["category"]["option"], "armour.boots");
        assert_eq!(filters["armour_filters"]["filters"]["ev"]["min"], 312.0);
        assert_eq!(filters["misc_filters"]["filters"]["ilvl"]["min"], 82.0);
        assert!(q["query"]["type"].is_null(), "category search sends no base type");

        s.game = Game::Poe2;
        let q = build_query(&s);
        let filters = &q["query"]["filters"];
        assert_eq!(filters["equipment_filters"]["filters"]["ev"]["min"], 312.0);
        assert_eq!(filters["type_filters"]["filters"]["ilvl"]["min"], 82.0);
        assert!(filters["armour_filters"].is_null());
    }

    #[test]
    fn query_uses_exact_base_when_asked() {
        let mut s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        s.use_base = true;
        let q = build_query(&s);
        assert_eq!(q["query"]["type"], "Slink Boots");
        assert!(q["query"]["filters"]["type_filters"].is_null());
    }

    #[test]
    fn magic_items_resolve_to_their_base() {
        let magic = parse("Item Class: Boots\nRarity: Magic\nFleet Slink Boots of the Fox\n--------\n").unwrap();
        assert_eq!(block(base_type(&magic, &cfg(Game::Poe1))).as_deref(), Some("Slink Boots"));
        let rare = parse(include_str!("../../dev/boots.txt")).unwrap();
        assert_eq!(block(base_type(&rare, &cfg(Game::Poe1))).as_deref(), Some("Slink Boots"));
    }

    fn by_id<'a>(s: &'a Spec, id: &str) -> &'a Filter {
        s.filters.iter().find(|f| f.id == FilterId::from(id)).unwrap_or_else(|| panic!("no {id} in {:?}", s.filters))
    }

    #[test]
    fn six_links_are_searched() {
        let s = spec_for(include_str!("../../dev/sixlink.txt"), Game::Poe1);
        let links = by_id(&s, "socket:links");
        assert_eq!((links.label.as_str(), links.min, links.enabled), ("Links: 6", Some(6.0), true));
        assert!(!by_id(&s, "socket:sockets").enabled);
        let q = build_query(&s);
        assert_eq!(q["query"]["filters"]["socket_filters"]["filters"]["links"]["min"], json!(6), "the API wants an integer");
        assert!(q["query"]["filters"]["socket_filters"]["filters"]["sockets"].is_null());
    }

    #[test]
    fn influences_and_special_items_are_searched() {
        let s = spec_for(include_str!("../../dev/influenced.txt"), Game::Poe1);
        assert!(by_id(&s, "pseudo.pseudo_has_hunter_influence").enabled);
        assert!(by_id(&s, "pseudo.pseudo_has_redeemer_influence").enabled);
        assert!(by_id(&s, "flag:fractured_item").enabled);
        assert!(!by_id(&s, "flag:veiled").enabled, "veiled is opt-in");
        let q = build_query(&s);
        assert_eq!(q["query"]["filters"]["misc_filters"]["filters"]["fractured_item"]["option"], "true");
        let ids: Vec<&str> =
            q["query"]["stats"][0]["filters"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
        assert!(ids.contains(&"pseudo.pseudo_has_hunter_influence"));
        // The same lines in a PoE 2 item: no influences there, and only the flags PoE 2 has.
        let s2 = spec_for(include_str!("../../dev/influenced.txt"), Game::Poe2);
        assert!(!s2.filters.iter().any(|f| f.tag == "influence"));
        assert!(s2.filters.iter().any(|f| f.id == FilterId::from("flag:fractured_item")));
        let synth = parse("Item Class: Rings\nRarity: Rare\nX\nSynthesised Opal Ring\n--------\nSynthesised Item\n").unwrap();
        let s2 = block(prepare(&synth, &cfg(Game::Poe2))).unwrap();
        assert!(!s2.filters.iter().any(|f| f.id == FilterId::from("flag:synthesised_item")), "PoE 2 has no synthesised items");
    }

    #[test]
    fn cluster_jewels_search_enchant_and_notables() {
        let s = spec_for(include_str!("../../dev/cluster.txt"), Game::Poe1);
        assert_eq!(s.category.as_deref(), Some("jewel.cluster"));
        for on in ["Adds 8 Passive Skills", "12% increased Fire Damage", "Prismatic Heart", "Burning Bright"] {
            assert!(filter(&s, on).enabled, "{on} should be ticked");
        }
        let small = filter(&s, "Added Small Passive Skills grant");
        assert_eq!((small.id.to_string().as_str(), small.min), ("enchant.stat_3948993189|13", None));
        assert_eq!(filter(&s, "Prismatic Heart").min, None, "notables have no value to compare");
        let q = build_query(&s);
        let stats = q["query"]["stats"][0]["filters"].as_array().unwrap();
        let opt = stats.iter().find(|f| f["id"] == "enchant.stat_3948993189").expect("option stat sent");
        assert_eq!(opt["value"], json!({ "option": 13 }));
    }

    #[test]
    fn poe2_rune_sockets() {
        let s = spec_for(include_str!("../../dev/runes-poe2.txt"), Game::Poe2);
        let rs = by_id(&s, "prop:rune_sockets");
        assert_eq!((rs.label.as_str(), rs.min, rs.enabled), ("Rune Sockets: 2", Some(2.0), false));
        assert!(!s.filters.iter().any(|f| matches!(f.id, FilterId::Item(ItemFilter::Socket, _))), "no PoE 1 socket filters");
        assert!(s.filters.iter().any(|f| f.tag == "rune"), "socketed runes are their own mods");
        let mut s = s;
        s.filters.iter_mut().for_each(|f| f.enabled = f.id == FilterId::from("prop:rune_sockets"));
        assert_eq!(build_query(&s)["query"]["filters"]["equipment_filters"]["filters"]["rune_sockets"]["min"], 2.0);
    }

    #[test]
    fn category_table() {
        assert_eq!(category("Quarterstaves"), Some("weapon.warstaff"));
        assert_eq!(category("Boots"), Some("armour.boots"));
        assert_eq!(category("Stackable Currency"), None);
    }

    #[test]
    fn search_fetches_listings_in_chunks_of_ten() {
        let s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        let r = block(search(&s, &cfg(Game::Poe1))).unwrap();
        assert_eq!(r.total, 13);
        assert_eq!(r.listings.len(), 13, "10 + 3 ids over two fetches");
        assert_eq!(r.listings[0].price, "1 chaos");
        assert!(r.listings[4].corrupted);
        let first = r.listings[0].asking.as_ref().unwrap();
        assert_eq!((first.amount, first.currency.as_str()), (1.0, "chaos"));
        // The mock's cheapest is 84 days old (`mock.rs`), less the moment the fetch took.
        assert!(["83d", "84d"].contains(&r.listings[0].age.as_str()), "{}", r.listings[0].age);
        assert_eq!(r.url, "https://www.pathofexile.com/trade/search/Standard/mock");
    }

    #[test]
    fn only_items_priced_by_their_listings_get_a_suggestion() {
        assert!(spec_for(include_str!("../../dev/boots.txt"), Game::Poe1).suggest_price);
        assert!(spec_for(include_str!("../../dev/waystone-poe2.txt"), Game::Poe2).suggest_price);
        assert!(!spec_for(include_str!("../../dev/divine.txt"), Game::Poe1).suggest_price);
        assert!(!spec_for(include_str!("../../dev/chaos-poe2.txt"), Game::Poe2).suggest_price);
    }

    #[test]
    fn mod_texts_are_the_explicit_and_implicit_stats() {
        let mods = block(mod_texts(Game::Poe1, "test")).unwrap();
        assert!(mods.iter().any(|m| m == "Monsters reflect #% of Elemental Damage"));
        assert!(!mods.iter().any(|m| m.contains("total")), "pseudo stats never show on an item");
        let mut unique = mods.clone();
        unique.dedup();
        assert_eq!(unique.len(), mods.len(), "each text once");
    }

    #[test]
    fn base_types_name_the_bases() {
        let bases = block(base_types(Game::Poe1, "test")).unwrap();
        assert!(bases.iter().any(|b| b == "Slink Boots"), "{bases:?}");
    }

    #[test]
    fn a_listing_keeps_its_asking_price_and_time() {
        let now = DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z").unwrap().to_utc();
        let r = json!({
            "listing": { "price": { "amount": 4.0, "currency": "exalted" }, "account": { "name": "Seller#1" },
                         "indexed": "2026-12-05T09:00:00Z" },
            "item": { "ilvl": 81, "corrupted": false },
        });
        let l = listing(&r, now);
        assert_eq!((l.price.as_str(), l.age.as_str(), l.ilvl), ("4 exalted", "3h", Some(81)));
        let listed = DateTime::parse_from_rfc3339("2026-12-05T09:00:00Z").unwrap().to_utc();
        assert_eq!(l.asking, Some(Asking { amount: 4.0, currency: "exalted".into(), listed }));
    }

    #[test]
    fn listings_over_a_week_old_are_marked_stale() {
        let now = DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z").unwrap().to_utc();
        let at = |listed: &str| json!({ "listing": { "price": { "amount": 1.0, "currency": "chaos" }, "indexed": listed } });
        let mut listings = vec![listing(&at("2026-11-20T12:00:00Z"), now), listing(&at("2026-12-04T12:00:00Z"), now), listing(&json!({}), now)];
        mark_stale(&mut listings, now);
        let stale: Vec<bool> = listings.iter().map(|l| l.stale).collect();
        assert_eq!(stale, [true, false, false], "15 days, 1 day, no listed time");
    }

    #[test]
    fn a_listing_without_a_price_has_nothing_to_suggest_from() {
        let now = Utc::now();
        let l = listing(&json!({ "listing": { "account": { "name": "Seller#2" }, "indexed": "2026-12-05T09:00:00Z" } }), now);
        assert_eq!((l.price.as_str(), l.asking), ("—", None));
    }

    #[test]
    fn leagues_are_filtered_by_realm() {
        let poe2 = block(leagues(Game::Poe2, "test")).unwrap();
        assert_eq!(poe2, vec!["Standard", "Mock League"]);
    }
}

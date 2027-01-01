//! Official trade API client (pathofexile.com/api/trade for PoE 1, /api/trade2 for PoE 2).

mod bounds;
mod default_search;
mod filter_id;
mod game_data;
mod item_type;
mod listed_item;
mod rarity_search;
mod spread;
mod stat_match;
mod stat_scope;
mod state_search;

use default_search::{default_search, resolve_base};
use game_data::GameData;

pub use filter_id::{FilterId, ItemFilter};
pub use item_type::ItemType;
pub use listed_item::{AffixRank, ListedItem, ListedMod, Property, Sockets};
pub use rarity_search::RaritySearch;
pub use spread::{Spread, widened_tolerance};
pub use state_search::StateSearch;

use crate::config::{Config, Game, ListingStatus, urlencode};
use crate::http;
use crate::item::Item;
use crate::ratelimit;
use crate::suggest::Asking;
use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::OnceCell;

/// How long a trade API request may take, waiting for the rate limiter not included.
const TIMEOUT: Duration = Duration::from_secs(15);

static DATA: [OnceCell<GameData>; 2] = [OnceCell::const_new(), OnceCell::const_new()];

#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    /// "4 exalted", or empty where the seller set none.
    pub price: String,
    pub seller: String,
    pub age: String,
    /// The item for sale, as the listing's pane shows it.
    pub item: ListedItem,
    /// Listed so long ago that it's dimmed and left out of the suggested price (`suggest`).
    pub stale: bool,
    /// The price and when it was listed, for the suggestion; `None` without a price or a time.
    pub asking: Option<Asking>,
}

#[derive(Debug, Clone)]
pub struct PriceResult {
    pub total: u64,
    pub listings: Vec<Listing>,
    pub url: String,
}

/// One toggleable search criterion shown in the overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct Filter {
    pub id: FilterId,
    pub label: String,
    pub tag: String,
    pub enabled: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Mod tier and possible roll range ("50–59") from advanced item text (Ctrl+Alt+C): the
    /// row's tag shows the tier, its tooltip both.
    pub tier: Option<u32>,
    pub range: Option<String>,
    /// Your item's roll on a stat filter's mod, as the mod writes it ("38", "3, 7"); `None` for
    /// other filters and for a mod searched by its text.
    pub roll: Option<String>,
    /// How the filter compares a listed item's value, which says which bounds its row offers.
    pub comparison: Comparison,
    /// What its bounds are spread around, for Widen; `None` for a filter Widen leaves as it is.
    pub spread: Option<Spread>,
}

/// How a filter compares a listed item's value with its bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// A minimum only, for a property more of which is never worse: armour, links, quality.
    AtLeast,
    /// A minimum and a maximum, for a mod's roll or an exact value such as a map's tier.
    Range,
    /// Only whether the item has it: an influence, a flag, a mod with no number.
    Presence,
}

impl Comparison {
    /// The row offers a minimum: everything but a yes/no filter.
    pub fn has_min(self) -> bool {
        match self {
            Comparison::AtLeast | Comparison::Range => true,
            Comparison::Presence => false,
        }
    }

    /// The row offers a maximum: a range only.
    pub fn has_max(self) -> bool {
        match self {
            Comparison::Range => true,
            Comparison::AtLeast | Comparison::Presence => false,
        }
    }
}

/// Everything needed to (re)run a search.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub game: Game,
    pub league: String,
    /// Which sellers' listings to search.
    pub status: ListingStatus,
    pub name: Option<String>,
    /// The type to search, as the game names it and as the trade site lists it.
    pub base: Option<ItemType>,
    pub use_base: bool,
    /// Trade category for the item class (e.g. "armour.boots"); searched when `use_base` is off.
    pub category: Option<String>,
    /// Whether the item itself is corrupted.
    pub corrupted: bool,
    pub search_corrupted: StateSearch,
    /// `None` for items sold by name, which have no rarity to search.
    pub search_rarity: Option<RaritySearch>,
    /// `None` for items that are never unidentified, the same ones that have no rarity.
    pub search_identified: Option<StateSearch>,
    pub class: String,
    pub item_level: Option<u32>,
    pub filters: Vec<Filter>,
    /// Whether the listings say what to list the item at (`suggest`). Not for currency,
    /// divination cards and gems: they sell in stacks or by level, and poe.ninja and the bulk
    /// exchange price them already.
    pub suggest_price: bool,
    /// The player's stat tolerance (percent) the filters were spread at, which Widen doubles.
    pub stat_tolerance: u32,
    /// Widen is on: the filters are spread at twice `stat_tolerance`.
    pub widened: bool,
}

pub(crate) async fn send(req: reqwest::RequestBuilder) -> Result<Value> {
    crate::devcache::json(req, send_live).await
}

/// Sends a trade API request over the network, after the rate limiter allows it (see
/// `ratelimit.rs`); every reply's limit headers feed back into the limiter.
async fn send_live(req: reqwest::RequestBuilder) -> Result<Value> {
    let req = req.timeout(TIMEOUT).build()?;
    let endpoint = ratelimit::endpoint(req.url().path());
    let sent = ratelimit::acquire(&endpoint).await?;
    let r = match http::execute(req).await {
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
    let v = send(http::get(format!("{}/data/leagues", game.api()), ua)).await?;
    #[derive(Deserialize)]
    struct L {
        id: String,
        realm: Option<String>,
    }
    let ls: Vec<L> = serde_json::from_value(v["result"].clone())?;
    Ok(ls.into_iter().filter(|l| l.realm.as_deref().is_none_or(|r| r == game.realm())).map(|l| l.id).collect())
}

async fn data(game: Game, ua: &str) -> Result<&'static GameData> {
    DATA[game as usize]
        .get_or_try_init(|| async {
            let (stats, items) = futures_util::try_join!(
                send(http::get(format!("{}/data/stats", game.api()), ua)),
                send(http::get(format!("{}/data/items", game.api()), ua)),
            )?;
            let data = GameData::from_replies(stats, items);
            log::info!("{} trade data: {} stats, {} bases", game.short(), data.stat_count(), data.bases().len());
            Ok(data)
        })
        .await
}

/// The texts of every mod an item can show as its own (the explicit and implicit stat groups),
/// sorted, each once: what a stash search must tell a marked mod apart from (`stash_search`).
pub async fn mod_texts(game: Game, ua: &str) -> Result<Vec<String>> {
    Ok(data(game, ua).await.context("Failed to load trade data")?.own_mod_texts())
}

/// Every base type ("Temple Map", "Waystone (Tier 15)"'s "Waystone"), which item names are made of.
pub async fn base_types(game: Game, ua: &str) -> Result<&'static [String]> {
    Ok(data(game, ua).await.context("Failed to load trade data")?.bases())
}

/// A listing from a fetch reply's `result` array for a search in `game`, as of `now`. Not yet
/// marked stale: that's decided with the suggested price (`suggest`).
fn listing(r: &Value, game: Game, now: DateTime<Utc>) -> Listing {
    let l = &r["listing"];
    let (amount, currency) = (l["price"]["amount"].as_f64(), l["price"]["currency"].as_str());
    let price = match (amount, currency) {
        (Some(a), Some(c)) => format!("{} {c}", (a * 100.0).round() / 100.0),
        _ => String::new(),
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
        item: ListedItem::from_fetch(&r["item"], game),
        stale: false,
        asking,
    }
}

/// Mark the listings a search for `status` found that were listed so long ago that they're faint
/// and left out of the suggested price (`suggest::is_stale`), as of `now`.
pub fn mark_stale(listings: &mut [Listing], status: ListingStatus, now: DateTime<Utc>) {
    for listing in listings {
        listing.stale = listing.asking.as_ref().is_some_and(|a| crate::suggest::is_stale(a.listed, status, now));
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

/// Base type for an item, or `None` when the trade data can't be loaded or doesn't know it.
pub async fn base_type(item: &Item, cfg: &Config) -> Option<String> {
    let d = data(cfg.game, &cfg.user_agent()).await.ok()?;
    resolve_base(item, d)
}

/// Build the default search for an item.
pub async fn prepare(item: &Item, cfg: &Config) -> Result<Spec> {
    let d = data(cfg.game, &cfg.user_agent()).await.context("Failed to load trade data")?;
    Ok(default_search(item, d, cfg))
}

/// Whole numbers go out as integers: some filters (links, sockets) reject `6.0`.
fn num(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 1e15 { json!(x as i64) } else { json!(x) }
}

/// An item filter's entry in its group of the query (`map_filters`, …): yes for a yes/no filter,
/// such as a flag or a map's blight, else its range.
fn group_entry(f: &Filter) -> Value {
    match f.comparison {
        Comparison::Presence => json!({ "option": "true" }),
        Comparison::AtLeast | Comparison::Range => range(f),
    }
}

fn range(f: &Filter) -> Value {
    let mut v = json!({});
    if let Some(m) = f.min {
        v["min"] = num(m)
    }
    if let Some(m) = f.max {
        v["max"] = num(m)
    }
    v
}

fn build_query(spec: &Spec) -> Value {
    let mut q = json!({ "status": { "option": spec.status.name() } });
    if let Some(n) = &spec.name {
        q["name"] = json!(n);
    }
    if let (true, Some(b)) = (spec.use_base, &spec.base) {
        q["type"] = b.query();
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
    if let Some(rarity) = spec.search_rarity.and_then(RaritySearch::option) {
        put("type_filters", "rarity", json!({ "option": rarity }));
    }
    if let Some(corrupted) = spec.search_corrupted.required() {
        put("misc_filters", "corrupted", json!({ "option": corrupted.to_string() }));
    }
    if let Some(identified) = spec.search_identified.and_then(StateSearch::required) {
        put("misc_filters", "identified", json!({ "option": identified.to_string() }));
    }
    let mut stats = Vec::new();
    for f in spec.filters.iter().filter(|f| f.enabled) {
        match &f.id {
            FilterId::Item(ItemFilter::Property, k) => {
                let g = match (k.as_str(), spec.game) {
                    ("pdps" | "edps" | "dps" | "aps" | "crit", Game::Poe1) => "weapon_filters",
                    _ => def_group,
                };
                put(g, k, group_entry(f));
            }
            FilterId::Item(ItemFilter::Misc, k) => {
                let g = if k == "gem_level" { "misc_filters" } else { lvl_group };
                put(g, k, group_entry(f));
            }
            FilterId::Item(ItemFilter::Map, k) => put("map_filters", k, group_entry(f)),
            FilterId::Item(ItemFilter::Socket, k) => put("socket_filters", k, group_entry(f)),
            FilterId::Item(ItemFilter::Flag, k) => put("misc_filters", k, group_entry(f)),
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
    let res = send(http::post(search_url, &ua).json(&body)).await?;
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
        let fetched = send(http::get(url, &ua)).await?;
        listings.extend(fetched["result"].as_array().into_iter().flatten().map(|r| listing(r, game, now)));
    }
    Ok(PriceResult { total, listings, url: game.web_search(&spec.league, &id) })
}

#[cfg(test)]
pub(crate) mod tests {
    //! Run against `mock.rs` (always on in tests): no network, deterministic data.
    use super::*;
    use crate::edited_spec::{Bound, EditedSpec};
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

    /// The spec `prepare` makes for `sample`, an item text from `dev/`, with the default config.
    pub(crate) fn spec_for(sample: &str, game: Game) -> Spec {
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
    fn widen_spreads_rolls_and_measured_properties_but_not_counts_or_a_maps_tier() {
        let spreads = |spec: &Spec, label: &str| filter(spec, label).spread.is_some();
        let armour = spec_for(include_str!("../../dev/sixlink.txt"), Game::Poe1);
        assert!(!armour.widened, "each check starts narrow");
        for spread in ["Armour: 1043", "+102 to maximum Life", "total maximum Life"] {
            assert!(spreads(&armour, spread), "{spread}");
        }
        for fixed in ["Quality: 20%", "Links: 6", "Sockets: 6", "Item Level: 86"] {
            assert!(!spreads(&armour, fixed), "{fixed}");
        }
        let axe = spec_for(include_str!("../../dev/axe.txt"), Game::Poe1);
        for spread in ["Physical DPS", "Elemental DPS", "Total DPS", "Attacks per Second", "Critical Chance"] {
            assert!(spreads(&axe, spread), "{spread}");
        }
        let map = spec_for(include_str!("../../dev/map.txt"), Game::Poe1);
        assert!(!spreads(&map, "Map Tier: 12"), "a map's tier is what it is");
        let waystone = spec_for(include_str!("../../dev/waystone-poe2.txt"), Game::Poe2);
        assert!(!spreads(&waystone, "Waystone Tier"));
        let ring = spec_for(include_str!("../../dev/influenced.txt"), Game::Poe1);
        assert!(!spreads(&ring, "Hunter influence"), "a yes/no filter");
    }

    #[test]
    fn each_comparison_offers_the_bounds_it_searches() {
        let offers = |c: Comparison| (c.has_min(), c.has_max());
        assert_eq!(offers(Comparison::AtLeast), (true, false));
        assert_eq!(offers(Comparison::Range), (true, true));
        assert_eq!(offers(Comparison::Presence), (false, false));
    }

    #[test]
    fn properties_search_at_least_mods_a_range_and_yes_no_filters_neither() {
        use Comparison::*;
        let armour = spec_for(include_str!("../../dev/sixlink.txt"), Game::Poe1);
        let of = |label: &str| filter(&armour, label).comparison;
        for property in ["Quality: 20%", "Armour: 1043", "Links: 6", "Sockets: 6", "Item Level: 86"] {
            assert_eq!(of(property), AtLeast, "{property}");
        }
        assert_eq!(of("+12% to all Elemental Resistances"), Range, "an implicit");
        assert_eq!(of("+102 to maximum Life"), Range, "an explicit");
        assert_eq!(of("total maximum Life"), Range, "a total");

        let ring = spec_for(include_str!("../../dev/influenced.txt"), Game::Poe1);
        for yes_no in ["Hunter influence", "Fractured item", "Has a veiled mod"] {
            assert_eq!(filter(&ring, yes_no).comparison, Presence, "{yes_no}");
        }

        let map = spec_for(include_str!("../../dev/map.txt"), Game::Poe1);
        assert_eq!(filter(&map, "Map Tier: 12").comparison, Range, "a map's tier is searched exactly, which a range can widen");
        assert_eq!(filter(&map, "Area contains a Mirage").comparison, Presence, "a mod with no number");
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
    fn min_only_stat_filters_search_at_least_the_roll_less_the_tolerance() {
        let sample = include_str!("../../dev/ring.txt");
        let mut c = cfg(Game::Poe1);
        c.trade.min_only = true;
        let s = block(prepare(&parse(sample).unwrap(), &c)).unwrap();
        let life = filter(&s, "+48 to maximum Life");
        assert_eq!((life.min, life.max), (Some(38.0), None), "48 less 20%, and no max");
        assert_eq!(life.comparison, Comparison::Range, "a max can still be typed in the overlay");
        let total = filter(&s, "total Elemental Resistance");
        assert_eq!((total.min, total.max), (Some(72.0), None), "totals are stat filters too");
        assert_eq!(filter(&s, "+27% to Fire Resistance").max, None, "implicits too");
    }

    #[test]
    fn poe2_searches_a_reduced_mod_as_its_increased_stat_with_a_minus() {
        // "19(20--10)% reduced Pack Size": the trade site lists only "#% increased Pack Size".
        let mut c = cfg(Game::Poe2);
        c.trade.min_from_tier = true;
        let s = block(prepare(&parse(include_str!("../../dev/tablet-breach-poe2.txt")).unwrap(), &c)).unwrap();
        let pack_size = filter(&s, "19% reduced Pack Size");
        assert!(pack_size.id.to_string().starts_with("explicit."));
        assert_eq!(pack_size.min, Some(-20.0), "20% reduced at worst is -20% increased");
    }

    #[test]
    fn poe2_searches_a_less_mod_as_its_more_stat_with_a_minus() {
        // "28(30-25)% less Cooldown Recovery Rate": the trade site lists only "#% more".
        let s = spec_for(include_str!("../../dev/waystone-poe2.txt"), Game::Poe2);
        let cooldown = filter(&s, "28% less Cooldown Recovery Rate");
        assert!(cooldown.id.to_string().starts_with("explicit."));
        assert_eq!((cooldown.min, cooldown.max, cooldown.range.as_deref()), (Some(-34.0), Some(-22.0), Some("25–30")));
    }

    #[test]
    fn min_only_leaves_the_max_of_a_minus_roll_empty_too() {
        // "28% less Cooldown Recovery Rate" is -28% more: the max is the end nearer zero, and
        // whether that's better depends on the mod, so the setting does what it says.
        let mut c = cfg(Game::Poe2);
        c.trade.min_only = true;
        let s = block(prepare(&parse(include_str!("../../dev/waystone-poe2.txt")).unwrap(), &c)).unwrap();
        let cooldown = filter(&s, "28% less Cooldown Recovery Rate");
        assert_eq!((cooldown.min, cooldown.max), (Some(-34.0), None));
    }

    #[test]
    fn a_reduced_roll_is_searched_give_or_take_the_tolerance() {
        // "3(10--10)% reduced Deliriousness" is -3% increased; 20% tolerance either side.
        let s = spec_for(include_str!("../../dev/tablet-poe2.txt"), Game::Poe2);
        let fog = filter(&s, "3% reduced Deliriousness");
        assert_eq!((fog.min, fog.max, fog.range.as_deref()), (Some(-4.0), Some(-2.0), Some("-10–10")));
    }

    #[test]
    fn poe2_matches_a_count_to_the_stat_written_for_one() {
        // The trade site lists "an additional wave"; the item has 5 of them.
        let s = spec_for(include_str!("../../dev/tablet-breach-poe2.txt"), Game::Poe2);
        let waves = filter(&s, "5 additional waves of Hiveborn Monsters");
        assert_eq!((waves.min, waves.max, waves.range.as_deref()), (Some(4.0), Some(6.0), Some("2–5")));
        filter(&s, "120 additional seconds to collapse");
        filter(&s, "4 additional Rare Monsters when Stabilised");
    }

    #[test]
    fn poe2_matches_a_stat_listed_over_several_lines() {
        // A tablet's implicit is one trade stat: "Adds an Otherworldy Breach to a Map \n# use remaining".
        let s = spec_for(include_str!("../../dev/tablet-breach-poe2.txt"), Game::Poe2);
        let implicit = filter(&s, "Adds an Otherworldy Breach to a Map\n5 uses remaining");
        assert!(implicit.id.to_string().starts_with("implicit."));
        assert_eq!((implicit.min, implicit.max), (Some(4.0), Some(6.0)));
        assert!(!s.filters.iter().any(|f| f.label == "5 uses remaining"), "the lines aren't searched apart too");
    }

    #[test]
    fn a_stat_with_numbers_of_its_own_searches_only_the_one_that_rolls() {
        // "… in the first 3.5 metres … to reach 7(7-10)% after 7 metres": the trade site keeps the
        // numbers that never roll.
        let s = spec_for(include_str!("../../dev/coin-far-shot-poe2.txt"), Game::Poe2);
        let far_shot = filter(&s, "Projectiles deal 0% more Hit damage");
        assert_eq!((far_shot.roll.as_deref(), far_shot.range.as_deref()), (Some("7"), Some("7–10")));
        assert_eq!((far_shot.min, far_shot.max), (Some(5.0), Some(9.0)), "7 give or take 20%, rounded outward");
    }

    #[test]
    fn a_coin_searches_the_charm_slot_stat_labelled_global() {
        // The trade site lists "# Charm Slot" for a belt's own and "# Charm Slot (Global)".
        let s = spec_for(include_str!("../../dev/coin-charm-slot-poe2.txt"), Game::Poe2);
        assert_eq!(filter(&s, "+1 Charm Slot").id.to_string(), "explicit.stat_554899692");
        filter(&s, "15% increased Blind Effect");
    }

    #[test]
    fn corrupted_is_searched_as_any_no_or_yes() {
        let unique = spec_for(include_str!("../../dev/unique.txt"), Game::Poe1);
        assert_eq!(unique.search_corrupted, StateSearch::No, "a clean unique: clean ones only");
        let corrupted = include_str!("../../dev/unique.txt").trim_end().to_string() + "\n--------\nCorrupted\n";
        assert_eq!(spec_for(&corrupted, Game::Poe1).search_corrupted, StateSearch::Yes, "a corrupted unique: corrupted ones only");
        let rare = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        assert_eq!(rare.search_corrupted, StateSearch::Any, "rares: either");
    }

    /// The `misc_filters` option the search for `spec` sends as `key`, null for none.
    fn misc_option(spec: &Spec, key: &str) -> Value {
        build_query(spec)["query"]["filters"]["misc_filters"]["filters"][key]["option"].clone()
    }

    #[test]
    fn corrupted_and_identified_are_sent_as_misc_filters_in_both_games() {
        // Sets what one option searches.
        type Search = fn(&mut Spec, StateSearch);
        let options: [(&str, Search); 2] = [
            ("corrupted", |spec, searched| spec.search_corrupted = searched),
            ("identified", |spec, searched| spec.search_identified = Some(searched)),
        ];
        for (sample, game) in [(include_str!("../../dev/boots.txt"), Game::Poe1), (include_str!("../../dev/boots-poe2.txt"), Game::Poe2)] {
            for (key, search) in options {
                let mut spec = spec_for(sample, game);
                for (searched, sent) in
                    [(StateSearch::Any, Value::Null), (StateSearch::No, json!("false")), (StateSearch::Yes, json!("true"))]
                {
                    search(&mut spec, searched);
                    assert_eq!(misc_option(&spec, key), sent, "{game:?} {key} {searched:?}");
                }
            }
        }
    }

    #[test]
    fn searches_the_items_own_rarity() {
        let rare = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        assert_eq!(rare.search_rarity, Some(RaritySearch::Rare));
        let unique = spec_for(include_str!("../../dev/unique.txt"), Game::Poe1);
        assert_eq!(unique.search_rarity, Some(RaritySearch::Unique));
        let magic = spec_for(include_str!("../../dev/waystone-magic-poe2.txt"), Game::Poe2);
        assert_eq!(magic.search_rarity, Some(RaritySearch::Magic));
    }

    #[test]
    fn rarity_is_sent_as_a_type_filter_in_both_games() {
        for (sample, game) in [(include_str!("../../dev/boots.txt"), Game::Poe1), (include_str!("../../dev/boots-poe2.txt"), Game::Poe2)] {
            let mut spec = spec_for(sample, game);
            let filters = |s: &Spec| build_query(s)["query"]["filters"]["type_filters"]["filters"].clone();
            let sent_for_each = [Value::Null, json!("nonunique"), json!("normal"), json!("magic"), json!("rare"), json!("unique")];
            for (searched, option) in RaritySearch::ALL.into_iter().zip(sent_for_each) {
                spec.search_rarity = Some(searched);
                assert_eq!(filters(&spec)["rarity"]["option"], option, "{game:?} {searched:?}");
                assert_eq!(filters(&spec)["category"], json!({ "option": "armour.boots" }), "{game:?}: beside the category");
            }
            spec.search_rarity = None;
            assert!(filters(&spec)["rarity"].is_null(), "{game:?}: no rarity of its own, no filter");
        }
    }

    #[test]
    fn maps_and_waystones_search_their_category_by_tier() {
        for (sample, game, cat, label, tier) in [
            (include_str!("../../dev/map.txt"), Game::Poe1, "map", "Map Tier: 12", 12.0),
            (include_str!("../../dev/waystone-poe2.txt"), Game::Poe2, "map.waystone", "Waystone Tier: 15", 15.0),
            (include_str!("../../dev/waystone-magic-poe2.txt"), Game::Poe2, "map.waystone", "Waystone Tier: 15", 15.0),
        ] {
            let s = spec_for(sample, game);
            assert_eq!((&s.base, s.use_base), (&None, false), "{label}: the base names only the tier");
            let t = filter(&s, label);
            assert_eq!((t.enabled, t.min, t.max), (true, Some(tier), Some(tier)));
            let q = build_query(&s);
            assert_eq!(q["query"]["filters"]["type_filters"]["filters"]["category"]["option"], cat);
            assert_eq!(q["query"]["filters"]["map_filters"]["filters"]["map_tier"], json!({ "min": tier as u32, "max": tier as u32 }));
            assert!(q["query"].get("type").is_none());
        }
    }

    #[test]
    fn a_waystone_searches_its_bonuses_item_rarity_and_pack_size_first() {
        let mut s = spec_for(include_str!("../../dev/waystone-rare-poe2.txt"), Game::Poe2);
        let bonuses: Vec<(String, &str, Option<f64>, bool)> = s
            .filters
            .iter()
            .filter(|f| matches!(&f.id, FilterId::Item(ItemFilter::Map, key) if key != "map_tier"))
            .map(|f| (f.id.to_string(), f.label.as_str(), f.min, f.enabled))
            .collect();
        assert_eq!(
            bonuses,
            [
                ("map:map_iir".to_string(), "Item Rarity: +27%", Some(27.0), true),
                ("map:map_packsize".to_string(), "Pack Size: +7%", Some(7.0), true),
                ("map:map_rare_monsters".to_string(), "Monster Rarity: +18%", Some(18.0), false),
                ("map:map_magic_monsters".to_string(), "Monster Effectiveness: +26%", Some(26.0), false),
                ("map:map_bonus".to_string(), "Waystone Drop Chance: +85%", Some(85.0), false),
            ]
        );
        s.filters.iter_mut().for_each(|f| f.enabled = matches!(f.id, FilterId::Item(ItemFilter::Map, _)));
        let map_filters = &build_query(&s)["query"]["filters"]["map_filters"]["filters"];
        assert_eq!(map_filters["map_iir"], json!({ "min": 27 }));
        assert_eq!(map_filters["map_bonus"], json!({ "min": 85 }));
        let juiced = spec_for(include_str!("../../dev/waystone-poe2.txt"), Game::Poe2);
        assert_eq!((by_id(&juiced, "map:map_iir").min, by_id(&juiced, "map:map_packsize").min), (Some(51.0), Some(18.0)));
    }

    #[test]
    fn a_poe1_map_searches_its_bonuses_with_item_quantity_and_rarity_on() {
        let bonuses = |s: &Spec| -> Vec<(String, String, Option<f64>, bool)> {
            s.filters
                .iter()
                .filter(|f| matches!(&f.id, FilterId::Item(ItemFilter::Map, key) if key != "map_tier"))
                .map(|f| (f.id.to_string(), f.label.clone(), f.min, f.enabled))
                .collect()
        };
        let row = |id: &str, label: &str, min: f64, on: bool| (id.to_string(), label.to_string(), Some(min), on);
        let s = spec_for(include_str!("../../dev/map.txt"), Game::Poe1);
        assert_eq!(
            bonuses(&s),
            [
                row("map:map_bonus", "Atlas Drops: +46%", 46.0, false),
                row("map:map_iir", "Item Rarity: +28%", 28.0, true),
                row("map:map_packsize", "Monster Pack Size: +18%", 18.0, false),
            ]
        );
        assert_eq!(build_query(&s)["query"]["filters"]["map_filters"]["filters"]["map_iir"], json!({ "min": 28 }));
        // Written, not copied: older maps, in the game's older copy form, still show their item
        // quantity, and the trade site still filters on it.
        let older = "Item Class: Maps\nRarity: Rare\nGrim Reaches\nTower Map\n--------\nMap Tier: 16\nItem Quantity: +72% (augmented)\n--------\nItem Level: 83\n";
        assert_eq!(bonuses(&spec_for(older, Game::Poe1)), [row("map:map_iiq", "Item Quantity: +72%", 72.0, true)]);
    }

    #[test]
    fn blighted_maps_search_their_blight() {
        let blighted = spec_for(include_str!("../../dev/map-blighted-rare.txt"), Game::Poe1);
        assert!(by_id(&blighted, "map:map_blighted").enabled);
        let q = build_query(&blighted);
        let map_filters = &q["query"]["filters"]["map_filters"]["filters"];
        assert_eq!(
            (&map_filters["map_blighted"], &map_filters["map_tier"]),
            (&json!({ "option": "true" }), &json!({ "min": 12, "max": 12 }))
        );
        let ravaged = spec_for(include_str!("../../dev/map-blight-ravaged.txt"), Game::Poe1);
        let q = build_query(&ravaged);
        assert_eq!(q["query"]["filters"]["map_filters"]["filters"]["map_uberblighted"], json!({ "option": "true" }));
        assert_eq!(q["query"]["filters"]["map_filters"]["filters"]["map_tier"], json!({ "min": 16, "max": 16 }));
        let plain = spec_for(include_str!("../../dev/map.txt"), Game::Poe1);
        assert!(!plain.filters.iter().any(|f| f.label.contains("Blight")));
    }

    #[test]
    fn a_blighted_maps_mods_are_searched_but_not_its_blight_implicits() {
        let s = spec_for(include_str!("../../dev/map-blighted-rare.txt"), Game::Poe1);
        assert_eq!(filter(&s, "+40% Monster Elemental Resistances").id.to_string(), "explicit.stat_1054098949");
        assert_eq!(filter(&s, "Unique Boss deals 25% increased Damage").id.to_string(), "explicit.stat_124877078");
        // The game's Ctrl+C marks implicits "(implicit)"; a copy from the trade site doesn't, so
        // these are read as explicit mods. The trade site lists them only as implicit stats, so
        // no explicit stat matches and they're left out, which costs nothing: the blight filter
        // already says what they do.
        let implicits = ["Area is infested with Fungal Growths", "Natural inhabitants of this area have been removed"];
        assert!(!s.filters.iter().any(|f| implicits.iter().any(|line| f.label.contains(line))));
    }

    /// `spec` after a player's edits in the overlay: a filter ticked, a max set (which ticks its
    /// filter), a min cleared, the exact base, clean items only, identified or not, any rarity but
    /// unique and any seller.
    fn edited_in_the_overlay(spec: Spec) -> Spec {
        let index = |label_part| spec.filters.iter().position(|f| f.label.contains(label_part)).unwrap();
        let (cold, evasion, speed) = (index("Cold Resistance"), index("Evasion Rating"), index("Movement Speed"));
        let mut edited = EditedSpec::new(spec);
        edited.toggle_filter(cold);
        edited.set_bound(evasion, Bound::Max, 400.0);
        edited.clear_bound(speed, Bound::Min);
        edited.toggle_base();
        edited.step_corrupted_search();
        edited.step_identified_search();
        edited.choose_rarity(RaritySearch::NonUnique);
        edited.toggle_sellers();
        edited.searched()
    }

    #[test]
    fn the_search_asks_for_the_spec_as_edited_in_the_overlay() {
        let poe1 = edited_in_the_overlay(spec_for(include_str!("../../dev/boots.txt"), Game::Poe1));
        assert_eq!(
            build_query(&poe1),
            json!({
                "query": {
                    "status": { "option": "any" },
                    "type": "Slink Boots",
                    "filters": {
                        "armour_filters": { "filters": { "ev": { "min": 312, "max": 400 } } },
                        "misc_filters": { "filters": { "corrupted": { "option": "false" } } },
                        "type_filters": { "filters": { "rarity": { "option": "nonunique" } } },
                    },
                    "stats": [{ "type": "and", "filters": [
                        { "id": "pseudo.pseudo_total_elemental_resistance", "value": { "min": 44, "max": 66 } },
                        { "id": "pseudo.pseudo_total_life", "value": { "min": 41, "max": 63 } },
                        { "id": "explicit.stat_2250533757", "value": { "max": 30 } },
                        { "id": "explicit.stat_4220027924", "value": { "min": 24, "max": 38 } },
                    ] }],
                },
                "sort": { "price": "asc" },
            })
        );

        let poe2 = edited_in_the_overlay(spec_for(include_str!("../../dev/boots-poe2.txt"), Game::Poe2));
        assert_eq!(
            build_query(&poe2),
            json!({
                "query": {
                    "status": { "option": "any" },
                    "type": "Dragonscale Boots",
                    "filters": {
                        "equipment_filters": { "filters": { "ev": { "min": 372, "max": 400 } } },
                        "misc_filters": { "filters": { "corrupted": { "option": "false" } } },
                        "type_filters": { "filters": { "rarity": { "option": "nonunique" } } },
                    },
                    "stats": [{ "type": "and", "filters": [
                        { "id": "pseudo.pseudo_total_elemental_resistance", "value": { "min": 19, "max": 29 } },
                        { "id": "pseudo.pseudo_total_life", "value": { "min": 30, "max": 46 } },
                        { "id": "explicit.stat_2250533757", "value": { "max": 18 } },
                        { "id": "explicit.stat_4220027924", "value": { "min": 19, "max": 29 } },
                    ] }],
                },
                "sort": { "price": "asc" },
            })
        );
    }

    #[test]
    fn sellers_back_from_any_search_the_status_the_check_started_with() {
        let mut spec = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        spec.status = ListingStatus::Available;
        let mut edited = EditedSpec::new(spec);
        edited.toggle_sellers();
        edited.toggle_sellers();
        assert_eq!(build_query(&edited.searched())["query"]["status"], json!({ "option": "available" }));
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
        let bounds = |label| {
            let f = filter(&s, label);
            (f.min, f.max)
        };
        assert_eq!(bounds("+52 to maximum Life"), (Some(41.0), Some(63.0)));
        assert_eq!(bounds("total Elemental Resistance"), (Some(44.0), Some(66.0)));
    }

    fn pseudos(s: &Spec) -> Vec<(String, &str, bool)> {
        s.filters.iter().filter(|f| f.tag == "pseudo").map(|f| (f.id.to_string(), f.label.as_str(), f.enabled)).collect()
    }

    #[test]
    fn poe1_ring_searches_totals() {
        let s = spec_for(include_str!("../../dev/ring.txt"), Game::Poe1);
        assert_eq!(
            pseudos(&s),
            vec![
                ("pseudo.pseudo_total_elemental_resistance".to_string(), "+90% total Elemental Resistance", true),
                ("pseudo.pseudo_total_life".to_string(), "+58 total maximum Life", true),
                ("pseudo.pseudo_total_resistance".to_string(), "+107% total Resistance", false),
            ]
        );
        assert!(filter(&s, "Chaos Resistance").enabled, "chaos isn't part of the elemental total");
        assert!(!filter(&s, "Fire Resistance").enabled, "implicits add to the total too");
        assert!(!filter(&s, "+48 to maximum Life").enabled);
        let q = build_query(&s);
        let ids: Vec<&str> = q["query"]["stats"][0]["filters"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
        assert!(ids.contains(&"pseudo.pseudo_total_elemental_resistance"));
        assert!(!ids.iter().any(|id| id.ends_with("stat_4220027924")), "cold resistance isn't searched on its own");
    }

    #[test]
    fn poe2_ring_searches_poe2_totals() {
        let s = spec_for(include_str!("../../dev/ring-poe2.txt"), Game::Poe2);
        assert_eq!(
            pseudos(&s),
            vec![
                ("pseudo.pseudo_total_elemental_resistance".to_string(), "+88% total Elemental Resistance", true),
                ("pseudo.pseudo_total_life".to_string(), "+61 total maximum Life", true),
                ("pseudo.pseudo_total_attributes".to_string(), "+32 total to Attributes", false),
            ]
        );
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
        assert!(filter(&s, "increased Spirit").id.to_string().starts_with("desecrated."), "desecrated mods keep their group");
        assert!(!s.filters.iter().any(|f| f.label.contains("Onslaught")), "unknown stats are skipped");
    }

    #[test]
    fn poe2_searches_a_granted_skill_among_the_skill_stats() {
        let s = spec_for(include_str!("../../dev/sceptre-poe2.txt"), Game::Poe2);
        let skill = filter(&s, "Grants Skill: Level 17 Skeletal Warrior Minion");
        assert!(skill.id.to_string().starts_with("skill."), "{}", skill.id);
        assert_eq!(skill.roll.as_deref(), Some("17"));
    }

    #[test]
    fn poe1_searches_a_less_or_reduced_mod_as_its_more_or_increased_stat_unless_listed_as_it_is() {
        let s = spec_for(include_str!("../../dev/map-juiced.txt"), Game::Poe1);
        let accuracy = filter(&s, "Players have 25% less Accuracy Rating");
        assert_eq!((accuracy.id.to_string().as_str(), accuracy.roll.as_deref()), ("explicit.stat_3667574329", Some("25")));
        assert_eq!((accuracy.min, accuracy.max), (Some(-30.0), Some(-20.0)), "25% less is -25% more");
        assert_eq!(filter(&s, "Players have 60% reduced effect of Non-Curse Auras from Skills").max, Some(-48.0));
        let flasks = filter(&s, "Players gain 20% reduced Flask Charges");
        assert_eq!((flasks.min, flasks.max), (Some(16.0), Some(24.0)), "PoE 1 lists this reduced stat of its own");
    }

    #[test]
    fn a_cluster_jewels_also_granted_small_passive_bonus_is_searched() {
        let s = spec_for(include_str!("../../dev/cluster-trap-mine.txt"), Game::Poe1);
        let chaos = filter(&s, "Added Small Passive Skills also grant: +5% to Chaos Resistance");
        assert_eq!((chaos.id.to_string().as_str(), chaos.roll.as_deref()), ("explicit.stat_1811604576", Some("5")));
    }

    #[test]
    fn a_relic_searches_its_mods_among_the_sanctum_stats() {
        let relics = [
            (include_str!("../../dev/relic.txt"), Game::Poe1, "Gain 4 Inspiration at the start of each Floor"),
            (include_str!("../../dev/relic.txt"), Game::Poe1, "15% chance to Avoid Resolve loss from Enemy Hits"),
            (include_str!("../../dev/relic-poe2.txt"), Game::Poe2, "10% increased Honour restored"),
            (include_str!("../../dev/relic-poe2.txt"), Game::Poe2, "6% increased maximum Honour"),
        ];
        for (text, game, label) in relics {
            assert!(filter(&spec_for(text, game), label).id.to_string().starts_with("sanctum."), "{game:?}: {label}");
        }
    }

    #[test]
    fn a_granted_skill_starts_off_and_leaves_few_mods_all_on() {
        // The base grants the skill and item level sets its level, so it says little about price.
        let sceptre = "Item Class: Sceptres\nRarity: Magic\nRattling Sceptre of Influence\n--------\nSpirit: 100\n--------\nItem Level: 79\n--------\nGrants Skill: Level 17 Skeletal Warrior Minion\n--------\n70% increased Presence Area of Effect\n";
        let s = spec_for(sceptre, Game::Poe2);
        assert!(!filter(&s, "Grants Skill").enabled);
        assert!(filter(&s, "70% increased Presence Area of Effect").enabled, "one mod of its own: on, as before");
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
        assert!(q["query"]["filters"]["type_filters"]["filters"]["category"].is_null());
    }

    #[test]
    fn magic_items_resolve_to_their_base() {
        let magic = parse("Item Class: Boots\nRarity: Magic\nFleet Slink Boots of the Fox\n--------\n").unwrap();
        assert_eq!(block(base_type(&magic, &cfg(Game::Poe1))).as_deref(), Some("Slink Boots"));
        let rare = parse(include_str!("../../dev/boots.txt")).unwrap();
        assert_eq!(block(base_type(&rare, &cfg(Game::Poe1))).as_deref(), Some("Slink Boots"));
    }

    #[test]
    fn a_transfigured_gem_is_searched_as_its_gems_type_and_discriminator() {
        // The trade site lists "Bladefall of Trarthus" as a kind of "Bladefall": there's no type
        // of that name to search.
        let s = spec_for(include_str!("../../dev/gem-transfigured.txt"), Game::Poe1);
        assert_eq!(s.base.as_ref().map(|base| base.name.as_str()), Some("Bladefall of Trarthus"), "named as the game names it");
        assert_eq!(build_query(&s)["query"]["type"], json!({ "option": "Bladefall", "discriminator": "alt_z" }));
        let plain = parse("Item Class: Skill Gems\nRarity: Gem\nBladefall\n--------\nLevel: 20 (Max)\n").unwrap();
        assert_eq!(build_query(&block(prepare(&plain, &cfg(Game::Poe1))).unwrap())["query"]["type"], "Bladefall");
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
        let ids: Vec<&str> = q["query"]["stats"][0]["filters"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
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
        assert_eq!(small.roll, None, "an option stat is listed with its numbers: none of them rolls");
        assert_eq!(filter(&s, "Prismatic Heart").min, None, "notables have no value to compare");
        let q = build_query(&s);
        let stats = q["query"]["stats"][0]["filters"].as_array().unwrap();
        let opt = stats.iter().find(|f| f["id"] == "enchant.stat_3948993189").expect("option stat sent");
        assert_eq!(opt["value"], json!({ "option": 13 }));
    }

    #[test]
    fn a_sceptre_searches_its_spirit() {
        let mut s = spec_for(include_str!("../../dev/sceptre-poe2.txt"), Game::Poe2);
        let spirit = by_id(&s, "prop:spirit");
        assert_eq!((spirit.label.as_str(), spirit.min, spirit.enabled), ("Spirit: 144", Some(144.0), false));
        s.filters.iter_mut().for_each(|f| f.enabled = f.id == FilterId::from("prop:spirit"));
        assert_eq!(build_query(&s)["query"]["filters"]["equipment_filters"]["filters"]["spirit"]["min"], 144.0);
    }

    #[test]
    fn a_large_cluster_jewels_type_is_one_stat_over_two_lines() {
        let s = spec_for(include_str!("../../dev/cluster-trap-mine.txt"), Game::Poe1);
        let kind = filter(&s, "12% increased Trap Damage\nAdded Small Passive Skills grant: 12% increased Mine Damage");
        assert_eq!((kind.id.to_string().as_str(), kind.enabled), ("enchant.stat_3948993189|33", true));
    }

    #[test]
    fn a_flasks_immunity_suffix_is_one_stat_over_two_lines() {
        let s = spec_for(include_str!("../../dev/flask-immunity.txt"), Game::Poe1);
        let immunity = filter(&s, "Grants Immunity to Bleeding for 8 seconds");
        assert_eq!((immunity.id.to_string().as_str(), immunity.roll.as_deref()), ("explicit.stat_182714578", Some("8, 8")));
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
    fn poe2_searches_quality_in_its_type_filters() {
        let s = spec_for(include_str!("../../dev/exceptional-poe2.txt"), Game::Poe2);
        let quality = by_id(&s, "misc:quality");
        assert_eq!((quality.label.as_str(), quality.min, quality.enabled), ("Quality: 21%", Some(21.0), true));
        assert_eq!(build_query(&s)["query"]["filters"]["type_filters"]["filters"]["quality"]["min"], json!(21));
    }

    #[test]
    fn exceptional_sockets_are_searched_for_a_normal_poe2_item() {
        let s = spec_for(include_str!("../../dev/exceptional-sockets-poe2.txt"), Game::Poe2);
        let sockets = by_id(&s, "prop:rune_sockets");
        assert_eq!((sockets.label.as_str(), sockets.min, sockets.enabled), ("Rune Sockets: 3", Some(3.0), true));
        assert!(!s.filters.iter().any(|f| f.id == FilterId::from("misc:quality")), "no quality to search");
    }

    #[test]
    fn exceptional_sockets_start_off_on_a_rare_which_sells_for_its_mods() {
        let rare = include_str!("../../dev/exceptional-sockets-poe2.txt").replace("Rarity: Normal", "Rarity: Rare\nGale Coat");
        assert!(!by_id(&spec_for(&rare, Game::Poe2), "prop:rune_sockets").enabled);
    }

    #[test]
    fn poe1_starts_no_socket_filter_on_for_an_exceptional_item() {
        // PoE 1 never names an item "Exceptional": the parser doesn't know the game, the search does.
        let s = spec_for(include_str!("../../dev/exceptional-sockets-poe2.txt"), Game::Poe1);
        assert!(s.filters.iter().filter(|f| f.tag == "socket").all(|f| !f.enabled), "{:?}", s.filters);
    }

    #[test]
    fn quality_starts_on_for_a_gem_or_past_20_percent() {
        let gem = "Item Class: Skill Gems\nRarity: Gem\nVaal Grace\n--------\nLevel: 20 (Max)\nQuality: +20% (augmented)\n--------\n";
        let samples = [
            (gem, Game::Poe1, "Quality: 20%", true),
            (gem, Game::Poe2, "Quality: 20%", true),
            (include_str!("../../dev/axe.txt"), Game::Poe1, "Quality: 8%", false),
            (include_str!("../../dev/sixlink.txt"), Game::Poe1, "Quality: 20%", false),
            (include_str!("../../dev/sceptre-poe2.txt"), Game::Poe2, "Quality: 20%", false),
            (include_str!("../../dev/exceptional-poe2.txt"), Game::Poe2, "Quality: 21%", true),
        ];
        for (sample, game, label, enabled) in samples {
            let s = spec_for(sample, game);
            let quality = by_id(&s, "misc:quality");
            assert_eq!((quality.label.as_str(), quality.enabled), (label, enabled), "{label} in {game:?}");
        }
        let boots = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        assert!(!boots.filters.iter().any(|f| f.id == FilterId::from("misc:quality")), "no Quality line");
    }

    #[test]
    fn poe1_searches_quality_in_its_misc_filters() {
        let mut s = spec_for(include_str!("../../dev/axe.txt"), Game::Poe1);
        s.filters.iter_mut().for_each(|f| f.enabled = f.id == FilterId::from("misc:quality"));
        assert_eq!(build_query(&s)["query"]["filters"]["misc_filters"]["filters"]["quality"]["min"], json!(8));
    }

    #[test]
    fn search_fetches_listings_in_chunks_of_ten() {
        let s = spec_for(include_str!("../../dev/boots.txt"), Game::Poe1);
        let r = block(search(&s, &cfg(Game::Poe1))).unwrap();
        assert_eq!(r.total, 13);
        assert_eq!(r.listings.len(), 13, "10 + 3 ids over two fetches");
        assert_eq!(r.listings[0].price, "1 chaos");
        assert!(r.listings[4].item.corrupted);
        let first = r.listings[0].asking.as_ref().unwrap();
        assert_eq!((first.amount, first.currency.as_str()), (1.0, "chaos"));
        // The mock's cheapest is 84 days old (`mock.rs`), less the moment the fetch took.
        assert!(["83d", "84d"].contains(&r.listings[0].age.as_str()), "{}", r.listings[0].age);
        assert_eq!(r.url, "https://www.pathofexile.com/trade/search/Standard/mock");
    }

    #[test]
    fn each_listing_keeps_the_item_its_fetch_returned() {
        let poe1 = block(search(&spec_for(include_str!("../../dev/boots.txt"), Game::Poe1), &cfg(Game::Poe1))).unwrap();
        assert_eq!(poe1.listings[0].item.name, "Maelström Road", "the mock's recorded PoE 1 boots");
        assert_eq!(poe1.listings[0].item.sockets.summary(), "4 sockets · 4-link", "PoE 1's linked sockets");
        let poe2 = block(search(&spec_for(include_str!("../../dev/boots-poe2.txt"), Game::Poe2), &cfg(Game::Poe2))).unwrap();
        assert_eq!(poe2.listings[0].item.name, "Foe Trail", "fetched with realm=poe2");
        assert_eq!(poe2.listings[0].item.mod_groups[0].kind, crate::item::ModKind::Rune);
        assert_eq!(poe2.listings[0].item.sockets.summary(), "1 of 1 filled", "PoE 2's augment sockets");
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
        let l = listing(&r, Game::Poe1, now);
        assert_eq!((l.price.as_str(), l.age.as_str(), l.item.item_level), ("4 exalted", "3h", Some(81)));
        let listed = DateTime::parse_from_rfc3339("2026-12-05T09:00:00Z").unwrap().to_utc();
        assert_eq!(l.asking, Some(Asking { amount: 4.0, currency: "exalted".into(), listed }));
    }

    #[test]
    fn listings_over_a_week_old_are_marked_stale_where_sellers_can_be_in_person() {
        let now = DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z").unwrap().to_utc();
        let at = |listed: &str| json!({ "listing": { "price": { "amount": 1.0, "currency": "chaos" }, "indexed": listed } });
        let mut listings = vec![
            listing(&at("2026-11-20T12:00:00Z"), Game::Poe1, now),
            listing(&at("2026-12-04T12:00:00Z"), Game::Poe1, now),
            listing(&json!({}), Game::Poe1, now),
        ];
        mark_stale(&mut listings, ListingStatus::Available, now);
        let stale: Vec<bool> = listings.iter().map(|l| l.stale).collect();
        assert_eq!(stale, [true, false, false], "15 days, 1 day, no listed time");
    }

    #[test]
    fn instant_buyout_listings_are_never_marked_stale() {
        // The PoE 1 boots in #198 as recorded: nine of the ten shown were listed 8–22 days before.
        let now = DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z").unwrap().to_utc();
        let hours_ago = |hours: i64| {
            let indexed = (now - chrono::TimeDelta::hours(hours)).to_rfc3339();
            listing(&json!({ "listing": { "price": { "amount": 1.0, "currency": "chaos" }, "indexed": indexed } }), Game::Poe1, now)
        };
        let mut listings: Vec<Listing> = [12, 516, 490, 480, 206, 526, 540, 499, 523, 528].map(hours_ago).to_vec();
        mark_stale(&mut listings, ListingStatus::Securable, now);
        assert!(listings.iter().all(|l| !l.stale));
    }

    #[test]
    fn a_listing_without_a_price_has_nothing_to_suggest_from() {
        let now = Utc::now();
        let l = listing(&json!({ "listing": { "account": { "name": "Seller#2" }, "indexed": "2026-12-05T09:00:00Z" } }), Game::Poe1, now);
        assert_eq!((l.price.as_str(), l.asking), ("", None));
    }

    #[test]
    fn leagues_are_filtered_by_realm() {
        let poe2 = block(leagues(Game::Poe2, "test")).unwrap();
        assert_eq!(poe2, vec!["Standard", "Mock League"]);
    }

    #[test]
    fn the_listing_status_is_searched_by_the_trade_sites_id_in_both_games() {
        for (game, sample) in [(Game::Poe1, include_str!("../../dev/unique.txt")), (Game::Poe2, include_str!("../../dev/sceptre-poe2.txt"))]
        {
            let mut spec = spec_for(sample, game);
            for (status, id) in
                [(ListingStatus::Securable, "securable"), (ListingStatus::Available, "available"), (ListingStatus::Any, "any")]
            {
                spec.status = status;
                assert_eq!(build_query(&spec)["query"]["status"], json!({ "option": id }), "{game:?}");
            }
        }
    }
}

//! poe.ninja exchange prices for stackables (currency, fragments, essences, cards, …).
//! Same API shape for both games: `/{poe1|poe2}/api/economy/exchange/current/overview`.

use crate::config::{Game, urlencode};
use crate::http;
use crate::number;
use anyhow::Result;
use reqwest::Url;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(15 * 60);

const POE1_TYPES: &[&str] =
    &["Currency", "Fragment", "Essence", "Fossil", "Resonator", "Oil", "DeliriumOrb", "Omen", "DivinationCard", "Tattoo", "Artifact"];
const POE2_TYPES: &[&str] = &[
    "Currency",
    "Fragments",
    "Essences",
    "Ritual",
    "Runes",
    "Delirium",
    "Breach",
    "Expedition",
    "Abyss",
    "SoulCores",
    "UncutGems",
    "Idols",
    "LineageSupportGems",
];

#[derive(Clone, Debug)]
pub struct Price {
    /// Value in each known currency id ("divine", "chaos", "exalted", …).
    values: HashMap<String, f64>,
    /// 7-day change in percent.
    pub change: f64,
    /// Where the item's icon is (an `https` URL, usually on GGG's image server), if poe.ninja has one.
    pub icon: Option<String>,
}

impl Price {
    /// e.g. ("≈ 1.20 divine · 257 chaos", "▲ 5% (7d) · stack of 12: 3.1 divine"); None when the
    /// value isn't known in the game's small currency.
    pub fn describe(&self, game: Game, stack: Option<u32>) -> Option<(String, String)> {
        let small = if game == Game::Poe2 && self.values.contains_key("exalted") { "exalted" } else { "chaos" };
        let show = |mult: f64| -> Option<String> {
            let s = self.values.get(small)? * mult;
            Some(match self.values.get("divine").map(|d| d * mult) {
                Some(d) if d >= 1.0 => format!("{} divine · {} {small}", number::short(d), number::short(s)),
                _ => format!("{} {small}", number::short(s)),
            })
        };
        // The currency prices are counted in says what a divine costs in it instead: an exalted
        // orb "≈ 1.00 exalted" says nothing.
        let main = match self.values.get("divine").filter(|d| **d > 0.0) {
            // Worth one of itself, give or take rounding when poe.ninja counts in another currency.
            Some(d) if self.values.get(small).is_some_and(|v| (v - 1.0).abs() < 0.01) => {
                format!("{} {small} per divine", number::short(1.0 / d))
            }
            _ => format!("≈ {}", show(1.0)?),
        };
        let arrow = if self.change >= 0.0 { "▲" } else { "▼" };
        let mut detail = format!("{arrow} {:.0}% (7d)", self.change.abs());
        if let Some(n) = stack.filter(|n| *n > 1) {
            detail.push_str(&format!(" · stack of {n}: {}", show(n as f64)?));
        }
        Some((main, detail))
    }

    /// Value in divine, for ordering items by worth.
    pub fn divine(&self) -> Option<f64> {
        self.values.get("divine").copied()
    }
}

/// Prices by lowercase item name.
pub type Table = HashMap<String, Price>;
/// Each league's table, with when it was fetched.
type LeagueTables = HashMap<(Game, String), (Instant, std::sync::Arc<Table>)>;
static CACHE: LazyLock<Mutex<LeagueTables>> = LazyLock::new(Default::default);

/// How long a poe.ninja request may take.
const TIMEOUT: Duration = Duration::from_secs(15);

async fn fetch_type(game: Game, league: &str, kind: &str, ua: &str) -> Result<Vec<(String, Price)>> {
    let seg = match game {
        Game::Poe1 => "poe1",
        Game::Poe2 => "poe2",
    };
    let url = format!("https://poe.ninja/{seg}/api/economy/exchange/current/overview?league={}&type={kind}", urlencode(league));
    let req = http::get(url, ua).timeout(TIMEOUT);
    let v = crate::devcache::json(req, |req| async move { Ok(req.send().await?.error_for_status()?.json::<Value>().await?) }).await?;
    let core = &v["core"];
    let primary = core["primary"].as_str().unwrap_or("chaos").to_string();
    // rates[c] = units of currency c per 1 primary.
    let mut rates: HashMap<String, f64> =
        core["rates"].as_object().into_iter().flatten().filter_map(|(k, r)| Some((k.clone(), r.as_f64()?))).collect();
    rates.insert(primary, 1.0);

    let items: HashMap<&str, (&str, Option<&str>)> = v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| Some((i["id"].as_str()?, (i["name"].as_str()?, i["image"].as_str()))))
        .collect();
    Ok(v["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let (name, image) = items.get(l["id"].as_str()?)?;
            let p = l["primaryValue"].as_f64()?;
            let values = rates.iter().map(|(c, r)| (c.clone(), p * r)).collect();
            let change = l["sparkline"]["totalChange"].as_f64().unwrap_or(0.0);
            Some((name.to_lowercase(), Price { values, change, icon: image.and_then(icon_url) }))
        })
        .collect())
}

/// GGG's image server, which serves the game's item art.
static IMAGE_SERVER: LazyLock<Url> = LazyLock::new(|| Url::parse("https://web.poecdn.com").expect("a fixed, valid URL"));

/// Where an item's art is. poe.ninja gives it as a path on GGG's image server
/// (`/gen/image/…/CurrencyModValues.png`) or, for some items, as the full URL. Only `https` is
/// kept: the icon provider would read a `file:` URL off the player's disk.
fn icon_url(image: &str) -> Option<String> {
    if image.is_empty() {
        return None;
    }
    let url = IMAGE_SERVER.join(image).ok()?;
    (url.scheme() == "https").then(|| url.into())
}

/// Every price poe.ninja has for the league, fetched at most every 15 minutes.
pub async fn table(game: Game, league: &str, ua: &str) -> std::sync::Arc<Table> {
    let key = (game, league.to_string());
    if let Some((at, t)) = CACHE.lock().unwrap().get(&key)
        && at.elapsed() < TTL
    {
        return t.clone();
    }
    let types = match game {
        Game::Poe1 => POE1_TYPES,
        Game::Poe2 => POE2_TYPES,
    };
    let results = futures_util::future::join_all(types.iter().map(|t| fetch_type(game, league, t, ua))).await;
    let mut map = Table::new();
    for r in results {
        match r {
            Ok(rows) => map.extend(rows),
            Err(e) => log::warn!("poe.ninja: {e}"),
        }
    }
    log::info!("poe.ninja {} {league}: {} prices", game.short(), map.len());
    let t = std::sync::Arc::new(map);
    CACHE.lock().unwrap().insert(key, (Instant::now(), t.clone()));
    t
}

/// How many of currency `cur` ("chaos", "exalted") one Divine Orb is worth.
pub async fn per_divine(game: Game, league: &str, cur: &str, ua: &str) -> Option<f64> {
    table(game, league, ua).await.get("divine orb")?.values.get(cur).copied()
}

/// e.g. ("≈ 1.20 divine · 257 chaos", "▲ 5% (7d) · stack of 12: 3.1 divine"); None if unknown.
pub async fn lookup(game: Game, league: &str, name: &str, stack: Option<u32>, ua: &str) -> Option<(String, String)> {
    table(game, league, ua).await.get(&name.to_lowercase())?.describe(game, stack)
}

#[cfg(test)]
mod tests {
    //! Run against `mock.rs` (always on in tests).
    use super::*;

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }

    #[test]
    fn poe1_price_in_divine_and_chaos_with_stack() {
        let (main, detail) = block(lookup(Game::Poe1, "Standard", "Divine Orb", Some(10), "test")).unwrap();
        assert_eq!(main, "≈ 1.00 divine · 182 chaos");
        assert_eq!(detail, "▲ 2% (7d) · stack of 10: 10.0 divine · 1820 chaos");
    }

    #[test]
    fn the_counting_currency_says_what_a_divine_costs() {
        let (main, _) = block(lookup(Game::Poe2, "Standard", "Exalted Orb", None, "test")).unwrap();
        assert_eq!(main, "400 exalted per divine");
        let (main, _) = block(lookup(Game::Poe1, "Standard", "Chaos Orb", None, "test")).unwrap();
        assert_eq!(main, "182 chaos per divine");
    }

    #[test]
    fn poe2_prices_small_currency_in_exalted() {
        let (main, detail) = block(lookup(Game::Poe2, "Standard", "chaos orb", None, "test")).unwrap();
        assert_eq!(main, "≈ 20.0 exalted");
        assert_eq!(detail, "▼ 1% (7d)");
    }

    #[test]
    fn divine_rate_in_small_currency() {
        assert_eq!(block(per_divine(Game::Poe1, "Standard", "chaos", "test")), Some(182.0));
        assert_eq!(block(per_divine(Game::Poe2, "Standard", "exalted", "test")), Some(400.0));
    }

    #[test]
    fn icons_are_on_ggg_image_server() {
        assert_eq!(
            icon_url("/gen/image/WzI1/2986e220b3/CurrencyModValues.png").as_deref(),
            Some("https://web.poecdn.com/gen/image/WzI1/2986e220b3/CurrencyModValues.png")
        );
    }

    #[test]
    fn absolute_icon_urls_are_kept() {
        let url = "https://web.poecdn.com/gen/image/WzI1/2986e220b3/CurrencyModValues.png";
        assert_eq!(icon_url(url).as_deref(), Some(url));
    }

    #[test]
    fn empty_or_malformed_image_has_no_icon() {
        assert_eq!(icon_url(""), None);
        assert_eq!(icon_url("https://[bad"), None);
    }

    #[test]
    fn scheme_relative_icon_urls_use_https() {
        assert_eq!(
            icon_url("//web.poecdn.com/gen/image/WzI1/2986e220b3/CurrencyModValues.png").as_deref(),
            Some("https://web.poecdn.com/gen/image/WzI1/2986e220b3/CurrencyModValues.png")
        );
    }

    #[test]
    fn icons_are_only_fetched_over_https() {
        assert_eq!(icon_url("file:///home/player/.ssh/id_ed25519"), None);
        assert_eq!(icon_url("http://web.poecdn.com/gen/image/x.png"), None);
    }

    #[test]
    fn unknown_item_has_no_price() {
        assert!(block(lookup(Game::Poe1, "Standard", "Mirror of Kalandra", None, "test")).is_none());
    }
}

//! GGG's Currency Exchange history: for each pair of items, how much of each changed hands in an
//! hour (<https://www.pathofexile.com/developer/docs/reference#currencyexchange>). It's public,
//! served from GGG's CDN, covers both games, and comes in hourly digests, so it's fetched at most
//! once an hour as GGG asks. Only the current league's pairs are kept.

use crate::config::Game;
use crate::http;
use anyhow::{Context, Result, anyhow};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HOUR: u64 = 3600;
/// How long after an hour ends GGG has its digest ready.
const DIGEST_DELAY: u64 = 5 * 60;
/// How long to wait before asking again after a failed fetch.
const RETRY_AFTER: u64 = 60;

/// What one item traded against another in the hour, in units of each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trade {
    /// Units of this item given.
    pub sold: f64,
    /// Units of the other item got for them.
    pub bought: f64,
}

impl Trade {
    /// Units of the other item one unit of this one fetched, on average.
    pub fn rate(self) -> f64 {
        self.bought / self.sold
    }
}

/// One league's trades in one hour, by item id and then the item it traded with.
#[derive(Debug, Default)]
pub struct TradeHour {
    /// Unix time of the hour's start.
    pub hour: u64,
    trades: HashMap<String, HashMap<String, Trade>>,
}

impl TradeHour {
    /// What `from` traded against `to`, if they were traded in the hour.
    pub fn trade(&self, from: &str, to: &str) -> Option<Trade> {
        self.trades.get(from)?.get(to).copied()
    }

    /// The items `from` traded against, with what it fetched.
    pub fn trades_from(&self, from: &str) -> impl Iterator<Item = (&str, Trade)> {
        self.trades.get(from).into_iter().flatten().map(|(to, t)| (to.as_str(), *t))
    }

    /// Every item traded in the hour.
    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.trades.keys().map(String::as_str)
    }

    /// Units of `item` that changed hands in the hour, against anything.
    pub fn volume(&self, item: &str) -> f64 {
        self.trades_from(item).map(|(_, t)| t.sold).sum()
    }

    fn is_empty(&self) -> bool {
        self.trades.is_empty()
    }
}

#[derive(Deserialize)]
struct Reply {
    next_change_id: u64,
    markets: Vec<Pair>,
}

#[derive(Deserialize)]
struct Pair {
    league: String,
    market_pair: [String; 2],
    volume_traded: HashMap<String, f64>,
}

/// The `league` part of the history for the hour starting at `hour`. Pairs with nothing traded
/// either way are left out, since they give no rate.
pub fn parse(reply: Value, hour: u64, league: &str) -> Result<TradeHour> {
    let reply: Reply = serde_json::from_value(reply).context("Unexpected reply from GGG's exchange history")?;
    let mut trades = TradeHour { hour, trades: HashMap::new() };
    if reply.next_change_id <= hour {
        // GGG hasn't digested this hour yet: the stream ends before it.
        return Ok(trades);
    }
    for pair in reply.markets.into_iter().filter(|p| p.league == league) {
        let [a, b] = pair.market_pair;
        let (Some(&va), Some(&vb)) = (pair.volume_traded.get(&a), pair.volume_traded.get(&b)) else { continue };
        if va <= 0.0 || vb <= 0.0 {
            continue;
        }
        trades.trades.entry(a.clone()).or_default().insert(b.clone(), Trade { sold: va, bought: vb });
        trades.trades.entry(b).or_default().insert(a, Trade { sold: vb, bought: va });
    }
    Ok(trades)
}

/// The start of the last hour that has ended at unix time `now`; GGG serves nothing of the
/// current one.
pub fn last_hour(now: u64) -> u64 {
    (now / HOUR).saturating_sub(1) * HOUR
}

/// When the digest of the hour after `hour` is due, so `hour`'s trades stop being the latest.
fn superseded_at(hour: u64) -> u64 {
    hour + 2 * HOUR + DIGEST_DELAY
}

fn url(game: Game, hour: u64) -> String {
    let realm = match game {
        Game::Poe1 => "",
        Game::Poe2 => "/poe2",
    };
    format!("https://web.poecdn.com/api/currency-exchange{realm}/{hour}")
}

/// How long an hour's history may take to load: it's over a megabyte, more than the other
/// lookups fetch.
const TIMEOUT: Duration = Duration::from_secs(20);

async fn fetch(game: Game, hour: u64, league: &str, ua: &str) -> Result<TradeHour> {
    let req = http::client().get(url(game, hour)).header("User-Agent", ua).timeout(TIMEOUT);
    let reply = crate::devcache::json(req, |req| async move {
        let bytes = req.send().await?.error_for_status()?.bytes().await?;
        // Over a megabyte of JSON: parse it off the async runtime.
        Ok(tokio::task::spawn_blocking(move || serde_json::from_slice::<Value>(&bytes)).await??)
    })
    .await
    .context("Couldn't load GGG's exchange history")?;
    let league = league.to_string();
    tokio::task::spawn_blocking(move || parse(reply, hour, &league)).await?
}

/// The latest hour of `league`'s trades. Right after an hour ends GGG may not have digested it
/// yet, so then it's the hour before.
async fn latest(game: Game, league: &str, ua: &str, now: u64) -> Result<TradeHour> {
    let hour = last_hour(now);
    let trades = fetch(game, hour, league, ua).await?;
    if !trades.is_empty() {
        return Ok(trades);
    }
    fetch(game, hour - HOUR, league, ua).await
}

/// What the last fetch for a game left, until `until` (unix time).
#[derive(Clone)]
struct Kept {
    league: String,
    until: u64,
    outcome: Outcome,
}

#[derive(Clone)]
enum Outcome {
    Fetched(Arc<TradeHour>),
    Failed,
}

impl Kept {
    /// Kept until the next digest is due, and for at least as long as a failure would be: when
    /// GGG is late with a digest, or the league had no trades, the hour fetched is already
    /// superseded on paper, and asking again at once would only fetch it again.
    fn fetched(league: &str, trades: Arc<TradeHour>, now: u64) -> Self {
        let until = superseded_at(trades.hour).max(now + RETRY_AFTER);
        Kept { league: league.to_string(), until, outcome: Outcome::Fetched(trades) }
    }

    fn failed(league: &str, now: u64) -> Self {
        Kept { league: league.to_string(), until: now + RETRY_AFTER, outcome: Outcome::Failed }
    }

    /// What to answer for `league` at `now` without fetching, if this still holds.
    fn answer(&self, league: &str, now: u64) -> Option<Result<Arc<TradeHour>>> {
        (self.league == league && now < self.until).then(|| match &self.outcome {
            Outcome::Fetched(trades) => Ok(trades.clone()),
            Outcome::Failed => Err(anyhow!("GGG's exchange history isn't available right now. Try again in a minute.")),
        })
    }
}

/// Per game: what the last fetch left, and a lock that lets one fetch run at a time, so opening
/// the window and picking an item don't download the history twice.
static KEPT: [Mutex<Option<Kept>>; Game::ALL.len()] = [const { Mutex::new(None) }; Game::ALL.len()];
static FETCHING: [tokio::sync::Mutex<()>; Game::ALL.len()] = [const { tokio::sync::Mutex::const_new(()) }; Game::ALL.len()];

fn kept_answer(game: Game, league: &str, now: u64) -> Option<Result<Arc<TradeHour>>> {
    KEPT[game as usize].lock().unwrap().as_ref()?.answer(league, now)
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `league`'s latest hour of trades, fetched at most once an hour (and after a failure, not
/// again for a minute).
pub async fn trade_hour(game: Game, league: &str, ua: &str) -> Result<Arc<TradeHour>> {
    if let Some(answer) = kept_answer(game, league, unix_now()) {
        return answer;
    }
    let _fetching = FETCHING[game as usize].lock().await;
    // Another call may have fetched it while this one waited.
    if let Some(answer) = kept_answer(game, league, unix_now()) {
        return answer;
    }
    let now = unix_now();
    let (kept, result) = match latest(game, league, ua, now).await {
        Ok(trades) => {
            log::info!("GGG exchange history {} {league}: {} items", game.short(), trades.trades.len());
            let trades = Arc::new(trades);
            (Kept::fetched(league, trades.clone(), now), Ok(trades))
        }
        Err(e) => (Kept::failed(league, now), Err(e)),
    };
    *KEPT[game as usize].lock().unwrap() = Some(kept);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
    const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";

    fn reply(markets: Value) -> Value {
        json!({ "next_change_id": 7200, "markets": markets })
    }

    fn pair(league: &str, a: &str, va: f64, b: &str, vb: f64) -> Value {
        json!({ "league": league, "market_id": format!("{a}|{b}"), "market_pair": [a, b],
                "volume_traded": { a: va, b: vb } })
    }

    #[test]
    fn a_pair_trades_both_ways_at_its_average_rate() {
        let t = parse(reply(json!([pair("Standard", CHAOS, 178226.0, DIVINE, 16002.0)])), 3600, "Standard").unwrap();
        assert_eq!(t.trade(DIVINE, CHAOS), Some(Trade { sold: 16002.0, bought: 178226.0 }));
        assert!((t.trade(DIVINE, CHAOS).unwrap().rate() - 11.14).abs() < 0.01, "about 11 chaos a divine");
        assert!((t.trade(CHAOS, DIVINE).unwrap().rate() - 0.0898).abs() < 0.001);
        assert_eq!(t.volume(DIVINE), 16002.0);
    }

    #[test]
    fn only_the_league_asked_for_is_kept() {
        let t = parse(
            reply(json!([pair("Standard", CHAOS, 10.0, DIVINE, 1.0), pair("Hardcore", CHAOS, 20.0, DIVINE, 1.0)])),
            3600,
            "Hardcore",
        )
        .unwrap();
        assert_eq!(t.trade(DIVINE, CHAOS).map(Trade::rate), Some(20.0));
    }

    #[test]
    fn pairs_with_nothing_traded_give_no_rate() {
        let t = parse(reply(json!([pair("Standard", CHAOS, 0.0, DIVINE, 3.0)])), 3600, "Standard").unwrap();
        assert!(t.is_empty());
    }

    #[test]
    fn an_hour_not_digested_yet_is_empty() {
        let v = json!({ "next_change_id": 3600, "markets": [pair("Standard", CHAOS, 10.0, DIVINE, 1.0)] });
        assert!(parse(v, 3600, "Standard").unwrap().is_empty());
    }

    #[test]
    fn a_malformed_reply_is_an_error() {
        assert!(parse(json!({ "markets": "nope" }), 3600, "Standard").is_err());
    }

    #[test]
    fn the_last_hour_is_the_one_that_has_ended() {
        assert_eq!(last_hour(7200), 3600);
        assert_eq!(last_hour(10799), 3600);
        assert_eq!(last_hour(100), 0);
    }

    #[test]
    fn an_hour_is_the_latest_until_the_next_digest_is_due() {
        // Fetched at 02:00:30 for 01:00–02:00, it holds until 03:05, when 02:00–03:00 is ready.
        assert_eq!(superseded_at(3600), 3 * 3600 + 300);
        // The hour before, fetched as a fallback at 02:01, holds only until 02:05.
        assert_eq!(superseded_at(0), 2 * 3600 + 300);
    }

    #[test]
    fn kept_trades_answer_for_their_league_until_superseded() {
        let kept = Kept::fetched("Standard", Arc::new(TradeHour { hour: 3600, ..Default::default() }), 2 * 3600);
        assert!(kept.answer("Standard", 3 * 3600).unwrap().is_ok());
        assert!(kept.answer("Hardcore", 3 * 3600).is_none(), "another league fetches");
        assert!(kept.answer("Standard", 3 * 3600 + 300).is_none(), "the next digest is due");
    }

    #[test]
    fn an_hour_fetched_late_still_holds_for_a_minute() {
        // 01:00–02:00 fetched at 03:10, after the 02:00–03:00 digest was due: GGG is late.
        let kept = Kept::fetched("Standard", Arc::new(TradeHour { hour: 3600, ..Default::default() }), 3 * 3600 + 600);
        assert!(kept.answer("Standard", 3 * 3600 + 659).unwrap().is_ok());
        assert!(kept.answer("Standard", 3 * 3600 + 660).is_none());
    }

    #[test]
    fn a_failure_holds_for_a_minute() {
        let kept = Kept::failed("Standard", 1000);
        assert!(kept.answer("Standard", 1059).unwrap().is_err());
        assert!(kept.answer("Standard", 1060).is_none());
    }

    #[test]
    fn poe2_has_its_own_realm() {
        assert_eq!(url(Game::Poe1, 3600), "https://web.poecdn.com/api/currency-exchange/3600");
        assert_eq!(url(Game::Poe2, 3600), "https://web.poecdn.com/api/currency-exchange/poe2/3600");
    }
}

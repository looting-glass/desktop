//! The currency window: what a stackable item is worth, and the best way to trade one into
//! another. Rates and the list of items come from GGG's Currency Exchange history
//! (`history.rs`), names from `names.rs`, and prices and icons from poe.ninja (`ninja.rs`).
//! [`items`], [`convert`] and [`check`] are what the window asks for; they return what it shows.

mod history;
mod latest;
mod listing;
mod names;
pub mod pins;
mod route;
pub mod search;

pub use latest::Latest;
pub use listing::listing_rates;
pub use route::Route;

use crate::config::{Config, Game, ListingStatus};
use crate::exchange::{self, PairOffers};
use crate::number;
use anyhow::Result;
use history::TradeHour;
use route::{NoRoute, Rates, Worth};
use serde::Serialize;

/// Where the window looks: the game and league it prices for, the listing status to check
/// offers with, and the User-Agent to ask with.
#[derive(Debug, Clone)]
pub struct Scope {
    pub game: Game,
    pub league: String,
    pub status: ListingStatus,
    pub ua: String,
}

impl Scope {
    pub fn of(cfg: &Config) -> Self {
        Scope { game: cfg.game, league: cfg.league().to_string(), status: cfg.trade.status, ua: cfg.user_agent() }
    }

    /// The name of exchange item `id`, or the id itself for one the table doesn't know yet.
    fn name(&self, id: &str) -> String {
        names::name(self.game, id).unwrap_or(id).to_string()
    }
}

/// An item the window offers to pick.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Item {
    /// The exchange history's id.
    pub id: String,
    pub name: String,
    /// Its icon on GGG's image server, or "" when poe.ninja has none.
    pub icon: String,
    /// poe.ninja's price ("≈ 1.20 divine · 257 chaos") and 7-day change, or "" when unknown.
    pub price: String,
    pub change: String,
    /// Its going price in divine (poe.ninja), for telling a misleading hour from a real rate.
    #[serde(skip)]
    pub worth: Option<f64>,
}

/// The item with exchange id `id` among `items`, which [`items`] listed.
pub fn listed_item<'a>(items: &'a [Item], id: &str) -> Option<&'a Item> {
    items.iter().find(|item| item.id == id)
}

/// The items traded in the league's latest hour on the exchange that have a name, most traded
/// first (by worth, where poe.ninja knows it).
pub async fn items(scope: &Scope) -> Result<Vec<Item>> {
    let trades = history::trade_hour(scope.game, &scope.league, &scope.ua).await?;
    let prices = crate::ninja::table(scope.game, &scope.league, &scope.ua).await;
    Ok(listed(&trades, scope.game, &prices))
}

fn listed(trades: &TradeHour, game: Game, prices: &crate::ninja::Table) -> Vec<Item> {
    let mut items: Vec<(f64, Item)> = trades
        .items()
        .filter_map(|id| {
            let name = names::name(game, id)?;
            let price = prices.get(&name.to_lowercase());
            let (shown, change) = price.and_then(|p| p.describe(game, None)).unwrap_or_default();
            let worth = price.and_then(|p| p.divine());
            let traded = trades.volume(id) * worth.unwrap_or(0.0);
            let icon = price.and_then(|p| p.icon.clone()).unwrap_or_default();
            Some((traded, Item { id: id.to_string(), name: name.to_string(), icon, price: shown, change, worth }))
        })
        .collect();
    items.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.name.cmp(&y.name)));
    items.into_iter().map(|(_, item)| item).collect()
}

/// One point of a route as the window shows it: an item's icon ("" when poe.ninja has none) and
/// how many of it ("300 Exalted Orb").
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RoutePoint {
    pub icon: String,
    pub text: String,
}

/// The ways to trade, as the window shows them.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct ConversionView {
    /// The direct trade, from what you have to what you want; empty without one.
    pub direct: Vec<RoutePoint>,
    /// The better route through one item in between; empty when there's none.
    pub better: Vec<RoutePoint>,
    /// The better route's heading: "11% more through Chaos Orb", or "Through Chaos Orb" with no
    /// direct trade to beat.
    pub better_title: String,
    /// Steps of the route a check would check: the better one when there is one.
    pub steps_to_check: usize,
    /// Why there's no route ("Nobody traded these two …"), or "".
    pub note: String,
    /// Which hour's trades the rates come from, in local time.
    pub rates: String,
}

/// A conversion: what the window shows, and the route a check would check.
pub struct Converted {
    pub view: ConversionView,
    pub route: Option<Route>,
}

/// The ways to trade `amount` of `have` into `want` (exchange ids) at the latest hour's rates.
/// `items` are what [`items`] listed, for the icons.
pub async fn convert(scope: &Scope, items: &[Item], have: &str, want: &str, amount: f64) -> Result<Converted> {
    let trades = history::trade_hour(scope.game, &scope.league, &scope.ua).await?;
    Ok(converted(scope, &trades, items, have, want, amount))
}

fn converted(scope: &Scope, trades: &TradeHour, items: &[Item], have: &str, want: &str, amount: f64) -> Converted {
    let rates = rates(trades.hour, &chrono::Local);
    let worth: Worth = items.iter().filter_map(|i| Some((i.id.clone(), i.worth?))).collect();
    match route::convert(Rates { trades, worth: &worth }, have, want, amount) {
        Ok(conversion) => {
            let points = |route: Option<&Route>| route.map_or_else(Vec::new, |r| route_points(scope, items, r));
            let better_title = conversion.better().map_or_else(String::new, |better| {
                let via = scope.name(&better.steps[0].to);
                match conversion.gain() {
                    Some(gain) => format!("{:.0}% more through {via}", gain * 100.0),
                    None => format!("Through {via}"),
                }
            });
            let view = ConversionView {
                direct: points(conversion.direct()),
                better: points(conversion.better()),
                better_title,
                steps_to_check: conversion.best().steps.len(),
                note: String::new(),
                rates,
            };
            Converted { view, route: Some(conversion.best().clone()) }
        }
        Err(why) => Converted { view: ConversionView { note: note(why).into(), rates, ..Default::default() }, route: None },
    }
}

/// The route as the items it passes through, with how many of each: what you start with, then
/// what each step gets.
fn route_points(scope: &Scope, items: &[Item], route: &Route) -> Vec<RoutePoint> {
    let point = |id: &str, amount: f64| RoutePoint {
        icon: listed_item(items, id).map(|i| i.icon.clone()).unwrap_or_default(),
        text: format!("{} {}", number::short(amount), scope.name(id)),
    };
    let start = route.steps.first().map(|s| point(&s.from, s.amount));
    start.into_iter().chain(route.steps.iter().map(|s| point(&s.to, s.got))).collect()
}

/// "Rates: trades on GGG's Currency Exchange, 17:00–18:00", for the hour starting at unix time
/// `hour`, in `zone`.
fn rates<Z: chrono::TimeZone>(hour: u64, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    let at = |t: u64| chrono::DateTime::from_timestamp(t as i64, 0).map(|t| t.with_timezone(zone).format("%H:%M").to_string());
    match (at(hour), at(hour + 3600)) {
        (Some(from), Some(to)) => format!("Rates: trades on GGG's Currency Exchange, {from}–{to}"),
        _ => "Rates: trades on GGG's Currency Exchange in the last hour".into(),
    }
}

fn note(why: NoRoute) -> &'static str {
    match why {
        NoRoute::SameItem => "Pick two different items.",
        NoRoute::NoAmount => "Enter how many you have.",
        NoRoute::NotEnoughTraded => "Not enough of these traded in the last hour for that amount.",
        NoRoute::OffPrice => "The last hour's trades of these were far off their going price, so they don't tell what you'd get.",
        NoRoute::NeverTraded => "Nobody traded these two in the last hour, directly or through one other currency.",
    }
}

/// A route's step checked against the bulk exchange's current offers, as the window shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedStep {
    /// "300 Exalted Orb → 16.7 Chaos Orb (18 exalted for 1, stock 400)", or why there's no offer.
    pub text: String,
    /// The search on the trade site, or "".
    pub url: String,
}

/// `route`'s amount traded along it at the cheapest current offers: one trade API request per
/// step, stopping at a step without offers.
pub async fn check(scope: &Scope, route: &Route) -> Result<Vec<CheckedStep>> {
    let mut checked = Vec::new();
    let mut amount = route.steps.first().map_or(0.0, |s| s.amount);
    for step in &route.steps {
        let (from, to) = (scope.name(&step.from), scope.name(&step.to));
        let offers = exchange::best_offer(scope.game, &scope.league, scope.status, &from, &to, &scope.ua).await?;
        let (shown, got) = checked_step(&from, &to, amount, offers);
        checked.push(shown);
        let Some(got) = got else { break };
        amount = got;
    }
    Ok(checked)
}

/// How `amount` of `from` fares against `to`'s offers, and what it gets at the cheapest.
fn checked_step(from: &str, to: &str, amount: f64, offers: PairOffers) -> (CheckedStep, Option<f64>) {
    match offers {
        PairOffers::Best { offer, url } => {
            let got = amount / offer.unit;
            let text = format!("{} {from} → {} {to} ({}, stock {})", number::short(amount), number::short(got), offer.ratio, offer.stock);
            (CheckedStep { text, url }, Some(got))
        }
        PairOffers::NoOffers { url } => (CheckedStep { text: format!("{from} → {to}: nobody offers this right now"), url }, None),
        PairOffers::NotListed(name) => {
            let text = format!("{from} → {to}: the trade site's exchange doesn't list {name}");
            (CheckedStep { text, url: String::new() }, None)
        }
    }
}

#[cfg(test)]
mod tests {
    //! Run against `mock.rs` (always on in tests).
    use super::*;

    const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
    const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
    const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }

    fn scope(game: Game) -> Scope {
        Scope { game, league: "Standard".into(), status: ListingStatus::Securable, ua: "test".into() }
    }

    #[test]
    fn items_are_named_priced_and_most_valuable_first() {
        let items = block(items(&scope(Game::Poe2))).unwrap();
        assert_eq!(items[0].name, "Divine Orb");
        assert_eq!(items[0].price, "≈ 1.00 divine · 400 exalted");
        assert_eq!(items[0].icon, "", "the mock has no icons");
        assert!(items.iter().any(|i| i.name == "Chaos Orb"));
    }

    #[test]
    fn conversion_shows_the_route_through_and_keeps_it_to_check() {
        let c = block(convert(&scope(Game::Poe2), &[], EXALTED, DIVINE, 300.0)).unwrap();
        let texts = |points: &[RoutePoint]| points.iter().map(|p| p.text.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&c.view.direct), ["300 Exalted Orb", "0.75 Divine Orb"]);
        assert_eq!(texts(&c.view.better), ["300 Exalted Orb", "16.7 Chaos Orb", "0.83 Divine Orb"], "300 / 18 / 20");
        assert_eq!(c.view.better_title, "11% more through Chaos Orb");
        assert_eq!(c.view.steps_to_check, 2);
        assert!(c.view.rates.starts_with("Rates: trades on GGG's Currency Exchange, "));
        let route = c.route.unwrap();
        assert_eq!(route.steps[0].from, EXALTED, "the route keeps exchange ids");
        assert_eq!(route.steps[1].to, DIVINE);
    }

    #[test]
    fn route_points_take_their_icons_from_the_listed_items() {
        let listed = |id: &str, icon: &str| Item { id: id.into(), icon: icon.into(), ..Item::default() };
        let items = [listed(EXALTED, "ex.png"), listed(CHAOS, "chaos.png")];
        let c = block(convert(&scope(Game::Poe2), &items, EXALTED, DIVINE, 300.0)).unwrap();
        let icons: Vec<_> = c.view.better.iter().map(|p| p.icon.as_str()).collect();
        assert_eq!(icons, ["ex.png", "chaos.png", ""], "divine isn't listed: no icon");
    }

    #[test]
    fn rates_name_the_hour_in_local_time() {
        assert_eq!(rates(3600 * 17, &chrono::Utc), "Rates: trades on GGG's Currency Exchange, 17:00–18:00");
        let cet = chrono::FixedOffset::east_opt(3600).unwrap();
        assert_eq!(rates(3600 * 23, &cet), "Rates: trades on GGG's Currency Exchange, 00:00–01:00");
    }

    #[test]
    fn no_route_is_a_note_not_an_error() {
        let c = block(convert(&scope(Game::Poe2), &[], EXALTED, "Metadata/Items/Currency/Nothing", 1.0)).unwrap();
        assert!(c.view.note.starts_with("Nobody traded"));
        assert!(c.route.is_none());
        let c = block(convert(&scope(Game::Poe2), &[], EXALTED, EXALTED, 1.0)).unwrap();
        assert_eq!(c.view.note, "Pick two different items.");
    }

    #[test]
    fn a_route_is_checked_step_by_step_at_the_cheapest_offers() {
        let route = block(convert(&scope(Game::Poe1), &[], EXALTED, DIVINE, 280.0)).unwrap().route.unwrap();
        assert_eq!(route.steps[1].from, CHAOS);
        let checked = block(check(&scope(Game::Poe1), &route)).unwrap();
        // The mock's cheapest offer is 14 of what you pay for 1, on every pair.
        let texts: Vec<_> = checked.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(
            texts,
            ["280 Exalted Orb → 20.0 Chaos Orb (70 chaos for 5, stock 40)", "20.0 Chaos Orb → 1.43 Divine Orb (70 chaos for 5, stock 40)"]
        );
    }

    #[test]
    fn a_step_without_offers_says_why_and_gets_nothing() {
        let (step, got) = checked_step("Chaos Orb", "Tabula Rasa", 3.0, PairOffers::NotListed("Tabula Rasa".into()));
        assert_eq!((step.text.as_str(), got), ("Chaos Orb → Tabula Rasa: the trade site's exchange doesn't list Tabula Rasa", None));
        let (step, got) = checked_step("Chaos Orb", "Divine Orb", 3.0, PairOffers::NoOffers { url: "u".into() });
        assert_eq!((step.text.as_str(), step.url.as_str(), got), ("Chaos Orb → Divine Orb: nobody offers this right now", "u", None));
    }
}

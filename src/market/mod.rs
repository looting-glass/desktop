//! The currency window: what a stackable item is worth, and the best way to trade one into
//! another. Rates and the list of items come from GGG's Currency Exchange history
//! (`history.rs`), names from `names.rs`, and prices and icons from poe.ninja (`ninja.rs`).
//! [`items`], [`convert`] and [`check`] are what the window asks for; they return what it shows.

mod history;
mod latest;
mod names;
mod route;
pub mod search;

pub use latest::Latest;
pub use route::Route;

use crate::config::{Config, Game};
use crate::exchange::{self, PairOffers};
use crate::number;
use anyhow::Result;
use history::TradeHour;
use route::NoRoute;
use serde::Serialize;

/// Where the window looks: the game and league it prices for, the listing status to check
/// offers with, and the User-Agent to ask with.
#[derive(Debug, Clone)]
pub struct Scope {
    pub game: Game,
    pub league: String,
    pub status: String,
    pub ua: String,
}

impl Scope {
    pub fn of(cfg: &Config) -> Self {
        Scope { game: cfg.game, league: cfg.league().to_string(), status: cfg.trade.status.clone(), ua: cfg.user_agent() }
    }

    /// The name of exchange item `id`, or the id itself for one the table doesn't know yet.
    fn name(&self, id: &str) -> String {
        names::name(self.game, id).unwrap_or(id).to_string()
    }
}

/// An item the window offers to pick.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Item {
    /// The exchange history's id.
    pub id: String,
    pub name: String,
    /// Its icon on GGG's image server, or "" when poe.ninja has none.
    pub icon: String,
    /// poe.ninja's price ("≈ 1.20 divine · 257 chaos") and 7-day change, or "" when unknown.
    pub price: String,
    pub change: String,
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
            let worth = trades.volume(id) * price.and_then(|p| p.divine()).unwrap_or(0.0);
            let icon = price.and_then(|p| p.icon.clone()).unwrap_or_default();
            Some((worth, Item { id: id.to_string(), name: name.to_string(), icon, price: shown, change }))
        })
        .collect();
    items.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.name.cmp(&y.name)));
    items.into_iter().map(|(_, item)| item).collect()
}

/// One trade of a route, as the window shows it: "300 Exalted Orb → 16.7 Chaos Orb", with
/// both items' icons ("" when poe.ninja has none).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StepView {
    pub from: String,
    pub to: String,
    pub from_icon: String,
    pub to_icon: String,
    pub amount: String,
    pub got: String,
}

/// The ways to trade, as the window shows them.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct ConversionView {
    pub direct: Vec<StepView>,
    pub better: Vec<StepView>,
    /// How much more the better route gets than the direct trade ("11%"), or "" with no direct
    /// trade to beat.
    pub gain: String,
    /// Steps of the route a check would check: the better one when there is one.
    pub steps_to_check: usize,
    /// Why there's no route ("Nobody traded these two …"), or "".
    pub note: String,
    /// Unix time of the hour the rates are from.
    pub hour: u64,
}

/// A conversion: what the window shows, and the route a check would check.
pub struct Converted {
    pub view: ConversionView,
    pub route: Option<Route>,
}

/// The ways to trade `amount` of `have` into `want` (exchange ids) at the latest hour's rates.
/// `items` are what [`items`] listed, for the steps' icons.
pub async fn convert(scope: &Scope, items: &[Item], have: &str, want: &str, amount: f64) -> Result<Converted> {
    let trades = history::trade_hour(scope.game, &scope.league, &scope.ua).await?;
    Ok(converted(scope, &trades, items, have, want, amount))
}

fn converted(scope: &Scope, trades: &TradeHour, items: &[Item], have: &str, want: &str, amount: f64) -> Converted {
    let hour = trades.hour;
    match route::convert(trades, have, want, amount) {
        Ok(conversion) => {
            let steps = |route: Option<&Route>| route.map_or_else(Vec::new, |r| step_views(scope, items, r));
            let view = ConversionView {
                direct: steps(conversion.direct()),
                better: steps(conversion.better()),
                gain: conversion.gain().map(|g| format!("{:.0}%", g * 100.0)).unwrap_or_default(),
                steps_to_check: conversion.best().steps.len(),
                note: String::new(),
                hour,
            };
            Converted { view, route: Some(conversion.best().clone()) }
        }
        Err(why) => Converted { view: ConversionView { note: note(why).into(), hour, ..Default::default() }, route: None },
    }
}

fn step_views(scope: &Scope, items: &[Item], route: &Route) -> Vec<StepView> {
    let icon = |id: &str| items.iter().find(|i| i.id == id).map(|i| i.icon.clone()).unwrap_or_default();
    route
        .steps
        .iter()
        .map(|s| StepView {
            from: scope.name(&s.from),
            to: scope.name(&s.to),
            from_icon: icon(&s.from),
            to_icon: icon(&s.to),
            amount: number::short(s.amount),
            got: number::short(s.got),
        })
        .collect()
}

fn note(why: NoRoute) -> &'static str {
    match why {
        NoRoute::SameItem => "Pick two different items.",
        NoRoute::NoAmount => "Enter how many you have.",
        NoRoute::NotEnoughTraded => "Not enough of these traded in the last hour for that amount.",
        NoRoute::NeverTraded => "Nobody traded these two in the last hour, directly or through one other currency.",
    }
}

/// A route's step checked against the bulk exchange's current offers, as the window shows it.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CheckedStep {
    pub from: String,
    pub to: String,
    pub amount: String,
    /// What `amount` gets at the cheapest offer, or "" when there's none.
    pub got: String,
    /// The cheapest offer ("18 exalted for 1") and its stock, or why there's none.
    pub offer: String,
    pub stock: u64,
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
        let offers = exchange::best_offer(scope.game, &scope.league, &scope.status, &from, &to, &scope.ua).await?;
        let got = match &offers {
            PairOffers::Best { offer, .. } => Some(amount / offer.unit),
            PairOffers::NoOffers { .. } | PairOffers::NotListed(_) => None,
        };
        checked.push(checked_step(from, to, amount, got, offers));
        let Some(got) = got else { break };
        amount = got;
    }
    Ok(checked)
}

fn checked_step(from: String, to: String, amount: f64, got: Option<f64>, offers: PairOffers) -> CheckedStep {
    let (offer, stock, url) = match offers {
        PairOffers::Best { offer, url } => (offer.ratio, offer.stock, url),
        PairOffers::NoOffers { url } => ("Nobody offers this right now".into(), 0, url),
        PairOffers::NotListed(name) => (format!("The trade site's exchange doesn't list {name}"), 0, String::new()),
    };
    CheckedStep { from, to, amount: number::short(amount), got: got.map(number::short).unwrap_or_default(), offer, stock, url }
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
        Scope { game, league: "Standard".into(), status: "online".into(), ua: "test".into() }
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
    fn conversion_names_its_steps_and_keeps_the_route_to_check() {
        let c = block(convert(&scope(Game::Poe2), &[], EXALTED, DIVINE, 300.0)).unwrap();
        assert_eq!(c.view.direct.len(), 1);
        let better: Vec<_> = c.view.better.iter().map(|s| (s.from.as_str(), s.to.as_str())).collect();
        assert_eq!(better, [("Exalted Orb", "Chaos Orb"), ("Chaos Orb", "Divine Orb")]);
        assert_eq!(c.view.better.last().unwrap().got, "0.83", "300 / 18 / 20");
        assert_eq!(c.view.gain, "11%");
        assert_eq!(c.view.steps_to_check, 2);
        let route = c.route.unwrap();
        assert_eq!(route.steps[0].from, EXALTED, "the route keeps exchange ids");
        assert_eq!(route.steps[1].to, DIVINE);
    }

    #[test]
    fn steps_take_their_icons_from_the_listed_items() {
        let listed = |id: &str, icon: &str| Item {
            id: id.into(),
            name: String::new(),
            icon: icon.into(),
            price: String::new(),
            change: String::new(),
        };
        let items = [listed(EXALTED, "ex.png"), listed(CHAOS, "chaos.png")];
        let c = block(convert(&scope(Game::Poe2), &items, EXALTED, DIVINE, 300.0)).unwrap();
        let icons: Vec<_> = c.view.better.iter().map(|s| (s.from_icon.as_str(), s.to_icon.as_str())).collect();
        assert_eq!(icons, [("ex.png", "chaos.png"), ("chaos.png", "")], "divine isn't listed: no icon");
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
        assert_eq!(checked.iter().map(|s| s.got.as_str()).collect::<Vec<_>>(), ["20.0", "1.43"]);
        assert_eq!(checked[1].amount, "20.0");
        assert_eq!(checked[0].offer, "70 chaos for 5");
    }

    #[test]
    fn a_step_without_offers_says_why() {
        let step = checked_step("Chaos Orb".into(), "Tabula Rasa".into(), 3.0, None, PairOffers::NotListed("Tabula Rasa".into()));
        assert_eq!(step.got, "");
        assert_eq!(step.offer, "The trade site's exchange doesn't list Tabula Rasa");
        let step = checked_step("Chaos Orb".into(), "Divine Orb".into(), 3.0, None, PairOffers::NoOffers { url: "u".into() });
        assert_eq!((step.offer.as_str(), step.url.as_str()), ("Nobody offers this right now", "u"));
    }
}

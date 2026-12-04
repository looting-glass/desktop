//! The best way to trade one item into another: straight across, or through one item in between
//! when that fetches more ("300 exalted → chaos → divine" beating "300 exalted → divine"). Rates
//! are the hour's average from the exchange history. One item in between at most: each step is
//! a trade API request when the route is checked on the exchange.
//!
//! An hour's average can mislead in a thin market: a handful of odd trades once made exalted
//! into divine "1238% better" through Carapace Catalysts. So a step counts only when your amount
//! is a small share of what traded in the hour, and when its rate is near the going rate that
//! poe.ninja's prices imply (where it knows both items).

use super::history::{Trade, TradeHour};
use std::collections::HashMap;

/// A route has to beat the direct trade by this much to be shown: less is lost to rounding and
/// to the rate moving while you trade.
const MIN_GAIN: f64 = 0.02;

/// What a step trusts an hour's rate for.
#[derive(Debug, Clone, Copy)]
struct Rules {
    /// The largest share of a pair's hourly volume your amount may be.
    max_share: f64,
    /// How far, as a fraction, the hour's rate may be from the going rate; None to not compare.
    max_deviation: Option<f64>,
}

impl Rules {
    const TRUSTED: Rules = Rules { max_share: 0.25, max_deviation: Some(0.25) };
    /// For saying why there's no route: any amount, at the going rate.
    const ANY_AMOUNT: Rules = Rules { max_share: f64::INFINITY, ..Rules::TRUSTED };
    /// For saying why there's no route: anything that traded.
    const ANY_TRADE: Rules = Rules { max_share: f64::INFINITY, max_deviation: None };

    /// Whether `amount` of the selling side can go through `trade` at its rate, `going` being
    /// the rate the items' prices imply, if known.
    fn trust(self, trade: Trade, amount: f64, going: Option<f64>) -> bool {
        let fair = match (self.max_deviation, going) {
            (Some(max), Some(going)) => (trade.rate() / going - 1.0).abs() <= max,
            _ => true,
        };
        amount <= trade.sold * self.max_share && fair
    }
}

/// Items' going prices, in divine, by exchange id (from poe.ninja).
pub type Worth = HashMap<String, f64>;

/// What routes are worked out from: the hour's trades and the items' going prices.
#[derive(Clone, Copy)]
pub struct Rates<'a> {
    pub trades: &'a TradeHour,
    pub worth: &'a Worth,
}

impl Rates<'_> {
    /// The going rate of `from` into `to` (units of `to` per `from`), when both have a price.
    fn going(&self, from: &str, to: &str) -> Option<f64> {
        Some(self.worth.get(from)? / self.worth.get(to)?).filter(|r| r.is_finite() && *r > 0.0)
    }
}

/// One trade of a route: `amount` of `from` traded into `to`.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub from: String,
    pub to: String,
    pub amount: f64,
    pub got: f64,
}

/// A chain of trades from what you have to what you want.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub steps: Vec<Step>,
}

impl Route {
    /// What the last trade gets.
    pub fn got(&self) -> f64 {
        self.steps.last().map_or(0.0, |s| s.got)
    }

    /// `amount` of `items[0]` traded along `items`, or None when a step wasn't traded in the hour
    /// or `rules` don't trust its rate for the amount.
    fn along(rates: Rates, rules: Rules, items: &[&str], amount: f64) -> Option<Route> {
        let mut steps = Vec::new();
        let mut amount = amount;
        for pair in items.windows(2) {
            let going = rates.going(pair[0], pair[1]);
            let trade = rates.trades.trade(pair[0], pair[1]).filter(|t| rules.trust(*t, amount, going))?;
            let got = amount * trade.rate();
            steps.push(Step { from: pair[0].into(), to: pair[1].into(), amount, got });
            amount = got;
        }
        Some(Route { steps })
    }
}

/// The ways to trade `amount` of `have` into `want`: at least one of the two.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    direct: Option<Route>,
    better: Option<Route>,
}

impl Conversion {
    /// Straight across, if that pair was traded.
    pub fn direct(&self) -> Option<&Route> {
        self.direct.as_ref()
    }

    /// Through one item in between, when it beats the direct trade (or there is none).
    pub fn better(&self) -> Option<&Route> {
        self.better.as_ref()
    }

    /// How much more `better` gets than `direct`, as a fraction (0.06 is 6% more).
    pub fn gain(&self) -> Option<f64> {
        Some(self.better.as_ref()?.got() / self.direct.as_ref()?.got() - 1.0)
    }

    /// The route to take: the better one when there is one.
    pub fn best(&self) -> &Route {
        self.better.as_ref().or(self.direct.as_ref()).expect("a conversion has a route")
    }
}

/// Why there's no way to trade one item into another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoRoute {
    /// The same item on both sides.
    SameItem,
    /// No amount, or a negative one.
    NoAmount,
    /// They were traded, but too little for the amount.
    NotEnoughTraded,
    /// They were traded, but far off their going price.
    OffPrice,
    /// Not traded in the hour, directly or through one item in between.
    NeverTraded,
}

/// The ways to trade `amount` of `have` into `want` at the hour's rates, or why there's none.
pub fn convert(rates: Rates, have: &str, want: &str, amount: f64) -> Result<Conversion, NoRoute> {
    if have == want {
        return Err(NoRoute::SameItem);
    }
    if amount <= 0.0 {
        return Err(NoRoute::NoAmount);
    }
    routes(rates, Rules::TRUSTED, have, want, amount).ok_or_else(|| {
        if routes(rates, Rules::ANY_AMOUNT, have, want, amount).is_some() {
            NoRoute::NotEnoughTraded
        } else if routes(rates, Rules::ANY_TRADE, have, want, amount).is_some() {
            NoRoute::OffPrice
        } else {
            NoRoute::NeverTraded
        }
    })
}

/// The direct trade and the best route through one item in between, or None with neither.
fn routes(rates: Rates, rules: Rules, have: &str, want: &str, amount: f64) -> Option<Conversion> {
    let direct = Route::along(rates, rules, &[have, want], amount);
    let to_beat = direct.as_ref().map_or(0.0, |d| d.got() * (1.0 + MIN_GAIN));
    let better = rates
        .trades
        .trades_from(have)
        .map(|(between, _)| between)
        .filter(|between| *between != want)
        .filter_map(|between| Route::along(rates, rules, &[have, between, want], amount))
        .filter(|route| route.got() > to_beat)
        .max_by(|a, b| a.got().total_cmp(&b.got()));
    (direct.is_some() || better.is_some()).then_some(Conversion { direct, better })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::history::parse;
    use serde_json::{Value, json};

    fn market(pairs: &[(&str, f64, &str, f64)]) -> TradeHour {
        let markets: Vec<Value> = pairs
            .iter()
            .map(|(a, va, b, vb)| json!({ "league": "L", "market_pair": [a, b], "volume_traded": { *a: va, *b: vb } }))
            .collect();
        parse(json!({ "next_change_id": 7200, "markets": markets }), 3600, "L").unwrap()
    }

    /// Converts with no going prices known, so only the volume rule applies.
    fn convert_in(trades: &TradeHour, have: &str, want: &str, amount: f64) -> Result<Conversion, NoRoute> {
        convert(Rates { trades, worth: &Worth::new() }, have, want, amount)
    }

    fn worth(prices: &[(&str, f64)]) -> Worth {
        prices.iter().map(|(id, divine)| (id.to_string(), *divine)).collect()
    }

    fn names(route: &Route) -> Vec<&str> {
        let mut items = vec![route.steps[0].from.as_str()];
        items.extend(route.steps.iter().map(|s| s.to.as_str()));
        items
    }

    // 1 divine = 13 exalted; 1 exalted = 10 chaos; 1 divine = 120 chaos. Exalted into divine
    // directly gives 1/13 each, through chaos 10/120 = 1/12: about 8% more.
    const HUB: &[(&str, f64, &str, f64)] =
        &[("div", 1000.0, "ex", 13000.0), ("ex", 50000.0, "chaos", 500000.0), ("chaos", 600000.0, "div", 5000.0)];

    #[test]
    fn the_better_route_goes_through_the_item_in_between() {
        let c = convert_in(&market(HUB), "ex", "div", 300.0).unwrap();
        assert_eq!(c.best(), c.better().unwrap());
        assert!((c.direct().unwrap().got() - 300.0 / 13.0).abs() < 1e-9);
        let better = c.better().unwrap();
        assert_eq!(names(better), ["ex", "chaos", "div"]);
        assert!((better.got() - 25.0).abs() < 1e-9, "300 ex → 3000 chaos → 25 div");
        assert!((c.gain().unwrap() - (25.0 * 13.0 / 300.0 - 1.0)).abs() < 1e-9);
    }

    #[test]
    fn no_better_route_when_the_direct_trade_is_best() {
        let c = convert_in(&market(HUB), "div", "ex", 10.0).unwrap();
        assert_eq!(c.best(), c.direct().unwrap());
        assert_eq!(c.better(), None, "div → chaos → ex gets 12 × 10 = 120 for 10, direct gets 130");
    }

    #[test]
    fn a_small_gain_is_not_worth_a_second_trade() {
        // Through c gets 1% more than direct.
        let c = convert_in(&market(&[("a", 100.0, "b", 100.0), ("a", 100.0, "c", 101.0), ("c", 100.0, "b", 100.0)]), "a", "b", 10.0)
            .unwrap();
        assert!(c.direct().is_some());
        assert_eq!(c.better(), None);
    }

    #[test]
    fn without_a_direct_pair_the_route_in_between_is_the_way() {
        let c = convert_in(&market(&[("a", 100.0, "c", 200.0), ("c", 100.0, "b", 50.0)]), "a", "b", 10.0).unwrap();
        assert_eq!(c.direct(), None);
        assert!((c.better().unwrap().got() - 10.0).abs() < 1e-9);
        assert_eq!(c.gain(), None);
    }

    #[test]
    fn a_step_only_counts_for_a_small_share_of_its_hour() {
        // The chaos → divine pair traded 2000 chaos: a quarter of that is 500.
        let thin = [("div", 1000.0, "ex", 13000.0), ("ex", 50000.0, "chaos", 500000.0), ("chaos", 2000.0, "div", 17.0)];
        assert_eq!(convert_in(&market(&thin), "ex", "div", 100.0).unwrap().better(), None, "1000 chaos: half the hour");
        assert!(convert_in(&market(&thin), "ex", "div", 40.0).unwrap().better().is_some(), "400 chaos fits");
    }

    #[test]
    fn a_rate_far_off_the_going_price_is_left_out() {
        // A real hour in PoE 2: a few odd trades made 300 exalted → 128 Carapace Catalysts →
        // 10.4 divine, against 0.78 divine straight across. poe.ninja prices a divine at 384
        // exalted and a catalyst at 1/12 divine, so 0.43 catalysts an exalted is 14 times off.
        let hour = market(&[
            ("ex", 300000.0, "div", 781.0),
            ("ex", 1236.0, "cat", 528.0),
            ("cat", 988.0, "div", 80.0),
        ]);
        let prices = worth(&[("ex", 1.0 / 384.0), ("div", 1.0), ("cat", 1.0 / 12.0)]);
        let c = convert(Rates { trades: &hour, worth: &prices }, "ex", "div", 300.0).unwrap();
        assert_eq!(c.better(), None);
        assert!((c.direct().unwrap().got() - 0.781).abs() < 1e-9);
        assert!(convert_in(&hour, "ex", "div", 300.0).unwrap().better().is_some(), "without prices, the odd hour wins");
    }

    #[test]
    fn says_why_there_is_no_route() {
        let t = market(HUB);
        assert_eq!(convert_in(&t, "div", "div", 5.0), Err(NoRoute::SameItem));
        assert_eq!(convert_in(&t, "div", "ex", 0.0), Err(NoRoute::NoAmount));
        assert_eq!(convert_in(&t, "div", "mirror", 1.0), Err(NoRoute::NeverTraded));
        assert_eq!(convert_in(&t, "div", "ex", 5000.0), Err(NoRoute::NotEnoughTraded), "a quarter of 1000 divine is 250");
        let odd = market(&[("a", 1000.0, "b", 5000.0)]);
        let prices = worth(&[("a", 1.0), ("b", 1.0)]);
        assert_eq!(convert(Rates { trades: &odd, worth: &prices }, "a", "b", 1.0), Err(NoRoute::OffPrice), "5 b an a, worth 1");
    }
}

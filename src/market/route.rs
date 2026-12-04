//! The best way to trade one item into another: straight across, or through one item in between
//! when that fetches more ("300 exalted → chaos → divine" beating "300 exalted → divine"). Rates
//! are the hour's average from the exchange history. One item in between at most: each step is
//! a trade API request when the route is checked on the exchange.

use super::history::{Trade, TradeHour};

/// A route has to beat the direct trade by this much to be shown: less is lost to rounding and
/// to the rate moving while you trade.
const MIN_GAIN: f64 = 0.02;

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
    /// or traded less than what you'd bring to it (the rate wouldn't hold for that much).
    fn along(trades: &TradeHour, items: &[&str], amount: f64) -> Option<Route> {
        let mut steps = Vec::new();
        let mut amount = amount;
        for pair in items.windows(2) {
            let trade = trades.trade(pair[0], pair[1]).filter(|t| carries(*t, amount))?;
            let got = amount * trade.rate();
            steps.push(Step { from: pair[0].into(), to: pair[1].into(), amount, got });
            amount = got;
        }
        Some(Route { steps })
    }
}

/// Whether a pair traded enough in the hour for `amount` to go through at its rate.
fn carries(trade: Trade, amount: f64) -> bool {
    amount <= trade.sold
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
    /// They were traded, but less than the amount needs.
    NotEnoughTraded,
    /// Not traded in the hour, directly or through one item in between.
    NeverTraded,
}

/// The ways to trade `amount` of `have` into `want` at the hour's rates, or why there's none.
pub fn convert(trades: &TradeHour, have: &str, want: &str, amount: f64) -> Result<Conversion, NoRoute> {
    if have == want {
        return Err(NoRoute::SameItem);
    }
    if amount <= 0.0 {
        return Err(NoRoute::NoAmount);
    }
    routes(trades, have, want, amount).ok_or_else(|| {
        // Would the smallest amount go through? Then it's the amount that's too big.
        match routes(trades, have, want, f64::MIN_POSITIVE) {
            Some(_) => NoRoute::NotEnoughTraded,
            None => NoRoute::NeverTraded,
        }
    })
}

/// The direct trade and the best route through one item in between, or None with neither.
fn routes(trades: &TradeHour, have: &str, want: &str, amount: f64) -> Option<Conversion> {
    let direct = Route::along(trades, &[have, want], amount);
    let to_beat = direct.as_ref().map_or(0.0, |d| d.got() * (1.0 + MIN_GAIN));
    let better = trades
        .trades_from(have)
        .map(|(between, _)| between)
        .filter(|between| *between != want)
        .filter_map(|between| Route::along(trades, &[have, between, want], amount))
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
        let c = convert(&market(HUB), "ex", "div", 300.0).unwrap();
        assert_eq!(c.best(), c.better().unwrap());
        assert!((c.direct().unwrap().got() - 300.0 / 13.0).abs() < 1e-9);
        let better = c.better().unwrap();
        assert_eq!(names(better), ["ex", "chaos", "div"]);
        assert!((better.got() - 25.0).abs() < 1e-9, "300 ex → 3000 chaos → 25 div");
        assert!((c.gain().unwrap() - (25.0 * 13.0 / 300.0 - 1.0)).abs() < 1e-9);
    }

    #[test]
    fn no_better_route_when_the_direct_trade_is_best() {
        let c = convert(&market(HUB), "div", "ex", 10.0).unwrap();
        assert_eq!(c.best(), c.direct().unwrap());
        assert_eq!(c.better(), None, "div → chaos → ex gets 12 × 10 = 120 for 10, direct gets 130");
    }

    #[test]
    fn a_small_gain_is_not_worth_a_second_trade() {
        // Through c gets 1% more than direct.
        let c = convert(&market(&[("a", 100.0, "b", 100.0), ("a", 100.0, "c", 101.0), ("c", 100.0, "b", 100.0)]), "a", "b", 10.0)
            .unwrap();
        assert!(c.direct().is_some());
        assert_eq!(c.better(), None);
    }

    #[test]
    fn without_a_direct_pair_the_route_in_between_is_the_way() {
        let c = convert(&market(&[("a", 100.0, "c", 200.0), ("c", 100.0, "b", 50.0)]), "a", "b", 10.0).unwrap();
        assert_eq!(c.direct(), None);
        assert!((c.better().unwrap().got() - 10.0).abs() < 1e-9);
        assert_eq!(c.gain(), None);
    }

    #[test]
    fn a_step_that_traded_less_than_you_bring_is_left_out() {
        // 300 exalted would turn into 3000 chaos, more than the 2000 chaos the chaos → divine
        // pair traded in the hour.
        let thin = [("div", 1000.0, "ex", 13000.0), ("ex", 50000.0, "chaos", 500000.0), ("chaos", 2000.0, "div", 17.0)];
        assert_eq!(convert(&market(&thin), "ex", "div", 300.0).unwrap().better(), None);
        assert!(convert(&market(&thin), "ex", "div", 100.0).unwrap().better().is_some(), "1000 chaos fits");
    }

    #[test]
    fn says_why_there_is_no_route() {
        let t = market(HUB);
        assert_eq!(convert(&t, "div", "div", 5.0), Err(NoRoute::SameItem));
        assert_eq!(convert(&t, "div", "ex", 0.0), Err(NoRoute::NoAmount));
        assert_eq!(convert(&t, "div", "mirror", 1.0), Err(NoRoute::NeverTraded));
        assert_eq!(convert(&t, "div", "ex", 5000.0), Err(NoRoute::NotEnoughTraded), "1000 divine traded");
    }
}

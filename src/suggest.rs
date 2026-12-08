//! The price to list an item at, from the listings a price check fetched, leaving out stale ones.

use crate::config::ListingStatus;
use crate::number;
use chrono::{DateTime, TimeDelta, Utc};

/// A listing this old in a search that takes in-person sellers most likely won't sell: an AFK
/// seller, or a price set to bait.
const STALE_AFTER: TimeDelta = TimeDelta::days(7);
/// How many of the cheapest listings that aren't stale the suggestion is the middle of: enough that one
/// undercutter or mistyped price can't set it, few enough to stay at the low end, where items sell.
const CHEAPEST: usize = 5;
/// Fewer listings than this, stale ones left out, say too little about the price.
const ENOUGH: usize = 3;

/// A listing's asking price and when it was listed, as the trade API gives them.
#[derive(Debug, Clone, PartialEq)]
pub struct Asking {
    pub amount: f64,
    /// The trade API's currency id: "chaos", "divine", "exalted", …
    pub currency: String,
    pub listed: DateTime<Utc>,
}

/// What to list the item at.
#[derive(Debug, Clone, PartialEq)]
pub enum Suggestion {
    /// About `amount` of `currency`, from that many `listings`.
    ListAt { amount: f64, currency: String, listings: usize },
    /// Too few listings, in currencies it could compare, to say.
    TooFew,
    /// Too few once the stale listings were left out: a search with plenty of matches, all old,
    /// shouldn't read as one that found nothing.
    TooFewRecent,
}

impl Suggestion {
    /// What the overlay says.
    pub fn text(&self) -> String {
        match self {
            Suggestion::ListAt { amount, currency, listings } => {
                format!("List at about {amount} {currency}, from {listings} listings")
            }
            Suggestion::TooFew => "Too few listings to suggest a price".into(),
            Suggestion::TooFewRecent => "Too few listings from the past week to suggest a price".into(),
        }
    }

    /// The note that prices an item in a premium stash tab or its own note: "~price 4 exalted".
    pub fn price_note(&self) -> Option<String> {
        match self {
            // f64's Display drops a whole number's ".0": "~price 4 exalted".
            Suggestion::ListAt { amount, currency, .. } => Some(format!("~price {amount} {currency}")),
            Suggestion::TooFew | Suggestion::TooFewRecent => None,
        }
    }
}

/// The price to list at, from listings cheapest first (as the trade API sorts them) that a search
/// for `status` found. `rate` gives units of one currency per unit of another ("chaos", "divine" →
/// 0.005).
pub fn suggest(listings: &[Asking], status: ListingStatus, rate: impl Fn(&str, &str) -> Option<f64>, now: DateTime<Utc>) -> Suggestion {
    let stale = |l: &Asking| is_stale(l.listed, status, now);
    // The rows down to the fifth that counts: a stale listing further down was never in the way.
    let looked_at = listings.iter().enumerate().filter(|(_, l)| !stale(l)).nth(CHEAPEST - 1).map_or(listings, |(i, _)| &listings[..=i]);
    let too_few = if looked_at.iter().any(stale) { Suggestion::TooFewRecent } else { Suggestion::TooFew };
    let cheapest: Vec<&Asking> = looked_at.iter().filter(|l| !stale(l)).collect();
    let Some(currency) = most_common_currency(&cheapest) else {
        return too_few;
    };
    let mut amounts: Vec<f64> = cheapest
        .iter()
        .filter_map(|l| if l.currency == currency { Some(l.amount) } else { Some(l.amount * rate(&l.currency, currency)?) })
        .collect();
    if amounts.len() < ENOUGH {
        return too_few;
    }
    amounts.sort_by(f64::total_cmp);
    Suggestion::ListAt { amount: number::significant(median(&amounts), 2), currency: currency.to_string(), listings: amounts.len() }
}

/// The currency most of `listings` ask in; the cheapest listing's of those tied.
fn most_common_currency<'a>(listings: &[&'a Asking]) -> Option<&'a str> {
    let count = |currency: &str| listings.iter().filter(|l| l.currency == currency).count();
    // `max_by_key` keeps the last of equals, so going backwards it keeps the cheapest.
    listings.iter().rev().max_by_key(|l| count(&l.currency)).map(|l| l.currency.as_str())
}

/// The middle of sorted, non-empty `amounts`; the mean of the middle two for an even count.
fn median(amounts: &[f64]) -> f64 {
    let mid = amounts.len() / 2;
    if amounts.len().is_multiple_of(2) { (amounts[mid - 1] + amounts[mid]) / 2.0 } else { amounts[mid] }
}

/// Whether a listing listed at `listed`, found by a search for `status`, is stale at `now`. An
/// instant-buyout listing can be bought with its seller away, so however old, it's still the price
/// to beat. A search that takes in-person sellers can't tell their listings apart from instant
/// buyout ones, so any old listing there may be an AFK seller's.
pub fn is_stale(listed: DateTime<Utc>, status: ListingStatus, now: DateTime<Utc>) -> bool {
    status.takes_in_person() && now - listed > STALE_AFTER
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z").unwrap().to_utc()
    }

    fn asking(amount: f64, currency: &str, hours_ago: i64) -> Asking {
        Asking { amount, currency: currency.into(), listed: now() - TimeDelta::hours(hours_ago) }
    }

    /// No currency converts into another.
    fn no_rates(_: &str, _: &str) -> Option<f64> {
        None
    }

    #[test]
    fn median_of_the_cheapest_five_listings() {
        let listings: Vec<Asking> = [2.0, 3.0, 4.0, 5.0, 6.0, 50.0].map(|a| asking(a, "chaos", 5)).to_vec();
        let expected = Suggestion::ListAt { amount: 4.0, currency: "chaos".into(), listings: 5 };
        assert_eq!(suggest(&listings, ListingStatus::Securable, no_rates, now()), expected);
    }

    #[test]
    fn stale_listings_are_left_out_where_sellers_can_be_in_person() {
        // The issue's example: the cheapest is 1 exalted, listed 84 days ago.
        let mut listings = vec![asking(1.0, "exalted", 84 * 24)];
        listings.extend([4.0, 4.0, 5.0].map(|a| asking(a, "exalted", 30)));
        let expected = Suggestion::ListAt { amount: 4.0, currency: "exalted".into(), listings: 3 };
        assert_eq!(suggest(&listings, ListingStatus::Any, no_rates, now()), expected);
    }

    #[test]
    fn too_few_listings_to_say() {
        assert_eq!(suggest(&[asking(7.0, "chaos", 1)], ListingStatus::Any, no_rates, now()), Suggestion::TooFew);
        assert_eq!(suggest(&[], ListingStatus::Securable, no_rates, now()), Suggestion::TooFew);
    }

    #[test]
    fn too_few_once_the_stale_are_left_out() {
        let all_stale: Vec<Asking> = [1.0, 2.0, 3.0, 4.0].map(|a| asking(a, "chaos", 10 * 24)).to_vec();
        assert_eq!(suggest(&all_stale, ListingStatus::Any, no_rates, now()), Suggestion::TooFewRecent);
        let one_fresh = [asking(1.0, "chaos", 10 * 24), asking(2.0, "chaos", 1)];
        assert_eq!(suggest(&one_fresh, ListingStatus::Available, no_rates, now()), Suggestion::TooFewRecent);
    }

    #[test]
    fn a_stale_listing_past_the_cheapest_five_leaves_age_out_of_it() {
        // Five fresh listings, too mixed to compare without rates; the stale one after them would
        // never have been among the cheapest five.
        let mut listings: Vec<Asking> =
            [(1.0, "chaos"), (2.0, "chaos"), (1.0, "divine"), (1.0, "mirror"), (1.0, "exalted")].map(|(a, c)| asking(a, c, 1)).to_vec();
        listings.push(asking(3.0, "chaos", 10 * 24));
        assert_eq!(suggest(&listings, ListingStatus::Any, no_rates, now()), Suggestion::TooFew);
    }

    #[test]
    fn old_instant_buyout_listings_count() {
        // The PoE 2 boots in #198 as recorded: all ten shown listed 40–91 days before.
        let listings: Vec<Asking> =
            [(1.0, 40), (1.0, 57), (1.0, 90), (2.0, 83), (2.0, 91), (3.0, 63), (4.0, 63), (5.0, 90), (5.0, 68), (5.0, 59)]
                .map(|(amount, days)| asking(amount, "exalted", days * 24))
                .to_vec();
        let expected = Suggestion::ListAt { amount: 1.0, currency: "exalted".into(), listings: 5 };
        assert_eq!(suggest(&listings, ListingStatus::Securable, no_rates, now()), expected);
    }

    #[test]
    fn old_listings_count_on_instant_buyout_only() {
        // The PoE 1 boots in #198 as recorded: 3 alch listed half a day before, then nine at
        // 1 chaos listed 8–22 days before.
        let mut listings = vec![asking(3.0, "alch", 12)];
        listings.extend([516, 490, 480, 206, 526, 540, 499, 523, 528].map(|hours| asking(1.0, "chaos", hours)));
        let expected = Suggestion::ListAt { amount: 1.0, currency: "chaos".into(), listings: 4 };
        assert_eq!(suggest(&listings, ListingStatus::Securable, no_rates, now()), expected);
        assert_eq!(suggest(&listings, ListingStatus::Available, no_rates, now()), Suggestion::TooFewRecent);
    }

    /// PoE 2's going rate: 200 exalted to a divine.
    fn poe2_rates(from: &str, to: &str) -> Option<f64> {
        match (from, to) {
            ("exalted", "divine") => Some(1.0 / 200.0),
            ("divine", "exalted") => Some(200.0),
            _ => None,
        }
    }

    /// Cheapest first, as the trade site sorts them: 150 ex, then three around a divine, then 260 ex.
    fn mixed() -> Vec<Asking> {
        vec![
            asking(150.0, "exalted", 2),
            asking(1.0, "divine", 3),
            asking(1.0, "divine", 4),
            asking(1.2, "divine", 5),
            asking(260.0, "exalted", 6),
        ]
    }

    #[test]
    fn mixed_currencies_are_priced_in_the_most_common() {
        // 0.75, 1, 1, 1.2 and 1.3 divine.
        let expected = Suggestion::ListAt { amount: 1.0, currency: "divine".into(), listings: 5 };
        assert_eq!(suggest(&mixed(), ListingStatus::Securable, poe2_rates, now()), expected);
    }

    #[test]
    fn listings_in_a_currency_without_a_rate_are_left_out() {
        let expected = Suggestion::ListAt { amount: 1.0, currency: "divine".into(), listings: 3 };
        assert_eq!(suggest(&mixed(), ListingStatus::Securable, no_rates, now()), expected);
        let mut mostly_exalted = mixed();
        mostly_exalted[1].currency = "exalted".into();
        mostly_exalted[1].amount = 190.0;
        // 150, 190 and 260 exalted remain; the two divine listings can't be compared.
        let expected = Suggestion::ListAt { amount: 190.0, currency: "exalted".into(), listings: 3 };
        assert_eq!(suggest(&mostly_exalted, ListingStatus::Securable, no_rates, now()), expected);
    }

    #[test]
    fn rounded_to_two_significant_figures() {
        let listings = [12.37, 12.4, 13.0].map(|a| asking(a, "chaos", 1));
        assert_eq!(
            suggest(&listings, ListingStatus::Securable, no_rates, now()),
            Suggestion::ListAt { amount: 12.0, currency: "chaos".into(), listings: 3 }
        );
    }

    #[test]
    fn says_what_to_list_at_and_from_what() {
        let list_at = Suggestion::ListAt { amount: 4.0, currency: "exalted".into(), listings: 5 };
        assert_eq!(list_at.text(), "List at about 4 exalted, from 5 listings");
        let fewer = Suggestion::ListAt { amount: 1.5, currency: "divine".into(), listings: 3 };
        assert_eq!(fewer.text(), "List at about 1.5 divine, from 3 listings");
        assert_eq!(Suggestion::TooFew.text(), "Too few listings to suggest a price");
        assert_eq!(Suggestion::TooFewRecent.text(), "Too few listings from the past week to suggest a price");
    }

    #[test]
    fn price_note_in_the_games_syntax() {
        let list_at = |amount: f64, currency: &str| Suggestion::ListAt { amount, currency: currency.into(), listings: 5 };
        assert_eq!(list_at(4.0, "exalted").price_note().as_deref(), Some("~price 4 exalted"));
        assert_eq!(list_at(1.5, "divine").price_note().as_deref(), Some("~price 1.5 divine"));
        assert_eq!(Suggestion::TooFew.price_note(), None);
        assert_eq!(Suggestion::TooFewRecent.price_note(), None);
    }

    #[test]
    fn a_listing_over_a_week_old_is_stale_where_sellers_can_be_in_person() {
        for status in [ListingStatus::Available, ListingStatus::Any] {
            assert!(!is_stale(now() - TimeDelta::hours(3), status, now()));
            assert!(!is_stale(now() - TimeDelta::days(7), status, now()), "exactly a week is still fresh");
            assert!(is_stale(now() - TimeDelta::days(7) - TimeDelta::minutes(1), status, now()));
            assert!(is_stale(now() - TimeDelta::days(84), status, now()));
        }
    }

    #[test]
    fn an_instant_buyout_listing_is_never_stale() {
        // The oldest of the PoE 2 boots in #198, still up after 91 days.
        assert!(!is_stale(now() - TimeDelta::days(91), ListingStatus::Securable, now()));
    }
}

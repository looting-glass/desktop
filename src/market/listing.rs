//! Rates between the currencies trade listings ask in, for the suggested price (`suggest`), from
//! the Currency Exchange history.

use super::history::{self, Trade, TradeHour};
use crate::config::Game;
use anyhow::Result;
use std::sync::Arc;

/// The game data path of each currency listings are priced in, by its trade API id ("chaos").
/// The Currency Exchange history names items only by path, the same in both games.
const LISTING_CURRENCIES: &[(&str, &str)] = &[
    ("chaos", "Metadata/Items/Currency/CurrencyRerollRare"),
    ("divine", "Metadata/Items/Currency/CurrencyModValues"),
    ("exalted", "Metadata/Items/Currency/CurrencyAddModToRare"),
    ("mirror", "Metadata/Items/Currency/CurrencyDuplicate"),
    ("alch", "Metadata/Items/Currency/CurrencyUpgradeToRare"),
    ("annul", "Metadata/Items/Currency/CurrencyRemoveMod"),
    ("regal", "Metadata/Items/Currency/CurrencyUpgradeMagicToRare"),
    ("vaal", "Metadata/Items/Currency/CurrencyCorrupt"),
    ("fusing", "Metadata/Items/Currency/CurrencyRerollSocketLinks"),
];

/// What the currencies trade listings ask in are worth in each other, at the latest hour's rates.
/// The direct pairs between these currencies are among the most traded on the exchange, so an
/// hour's average is a fair rate for them (unlike the thin markets `route` guards against).
pub struct ListingRates(Arc<TradeHour>);

impl ListingRates {
    /// Units of `to` one `from` fetched in the hour (trade API ids), when the two traded directly.
    pub fn rate(&self, from: &str, to: &str) -> Option<f64> {
        let path = |id: &str| LISTING_CURRENCIES.iter().find(|(trade_id, _)| *trade_id == id).map(|&(_, path)| path);
        self.0.trade(path(from)?, path(to)?).map(Trade::rate).filter(|r| r.is_finite() && *r > 0.0)
    }
}

/// The latest hour's rates for listing currencies (fetched at most once an hour, see `history`).
pub async fn listing_rates(game: Game, league: &str, ua: &str) -> Result<ListingRates> {
    Ok(ListingRates(history::trade_hour(game, league, ua).await?))
}

#[cfg(test)]
mod tests {
    //! Run against `mock.rs` (always on in tests).
    use super::*;

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }

    #[test]
    fn listing_currencies_convert_either_way_round() {
        let rates = block(listing_rates(Game::Poe2, "Standard", "test")).unwrap();
        // The mock's hour: 1000 divine for 400000 exalted.
        assert_eq!(rates.rate("divine", "exalted"), Some(400.0));
        assert_eq!(rates.rate("exalted", "divine"), Some(1.0 / 400.0));
        assert_eq!(rates.rate("mirror", "divine"), None, "not traded in the hour");
        assert_eq!(rates.rate("chaos", "splinter-of-xoph"), None, "not a listing currency we know");
    }
}

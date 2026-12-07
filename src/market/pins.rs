//! The trades pinned in the currency window, matched to the items traded right now.

use super::Item;
use crate::config::CurrencyPin;

/// A pinned trade, with both its items.
#[derive(Debug, Clone, PartialEq)]
pub struct PinnedTrade {
    pub have: Item,
    pub want: Item,
}

/// The pinned trades, in the order they were pinned; a trade with an item not traded in this
/// league right now is left out.
pub fn pinned(items: &[Item], pins: &[CurrencyPin]) -> Vec<PinnedTrade> {
    let find = |id: &str| items.iter().find(|item| item.id == id).cloned();
    pins.iter().filter_map(|pin| Some(PinnedTrade { have: find(&pin.have)?, want: find(&pin.want)? })).collect()
}

/// Whether the trade of `have` into `want` (exchange ids) is one of `pins`.
pub fn is_pinned(pins: &[CurrencyPin], have: &str, want: &str) -> bool {
    pins.iter().any(|pin| pin.have == have && pin.want == want)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, name: &str) -> Item {
        Item { id: id.into(), name: name.into(), ..Item::default() }
    }

    fn pin(have: &str, want: &str) -> CurrencyPin {
        CurrencyPin { have: have.into(), want: want.into() }
    }

    #[test]
    fn pins_keep_their_order_and_skip_items_not_traded() {
        let items = [item("div", "Divine Orb"), item("chaos", "Chaos Orb"), item("ex", "Exalted Orb")];
        let pins = [pin("ex", "div"), pin("gone", "div"), pin("chaos", "ex")];
        let shown = pinned(&items, &pins);
        let names: Vec<_> = shown.iter().map(|p| (p.have.name.as_str(), p.want.name.as_str())).collect();
        assert_eq!(names, [("Exalted Orb", "Divine Orb"), ("Chaos Orb", "Exalted Orb")]);
    }

    #[test]
    fn a_trade_is_pinned_one_way_only() {
        let pins = [pin("ex", "div")];
        assert!(is_pinned(&pins, "ex", "div"));
        assert!(!is_pinned(&pins, "div", "ex"), "the other way is another trade");
        assert!(!is_pinned(&pins, "ex", "chaos"));
        assert!(!is_pinned(&[], "ex", "div"));
    }
}

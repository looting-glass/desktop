//! The trades pinned in the currency window, matched to the items traded right now.

use super::Item;
use crate::config::CurrencyPin;
use serde::Serialize;

/// A pinned trade, with both its items.
#[derive(Debug, Serialize, PartialEq)]
pub struct PinnedTrade<'a> {
    pub have: &'a Item,
    pub want: &'a Item,
}

/// The pinned trades, in the order they were pinned; a trade with an item not traded in this
/// league right now is left out.
pub fn pinned<'a>(items: &'a [Item], pins: &[CurrencyPin]) -> Vec<PinnedTrade<'a>> {
    let find = |id: &str| items.iter().find(|item| item.id == id);
    pins.iter().filter_map(|pin| Some(PinnedTrade { have: find(&pin.have)?, want: find(&pin.want)? })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, name: &str) -> Item {
        Item { id: id.into(), name: name.into(), icon: String::new(), price: String::new(), change: String::new() }
    }

    #[test]
    fn pins_keep_their_order_and_skip_items_not_traded() {
        let items = [item("div", "Divine Orb"), item("chaos", "Chaos Orb"), item("ex", "Exalted Orb")];
        let pin = |have: &str, want: &str| CurrencyPin { have: have.into(), want: want.into() };
        let pins = [pin("ex", "div"), pin("gone", "div"), pin("chaos", "ex")];
        let shown: Vec<_> = pinned(&items, &pins).iter().map(|p| (p.have.name.as_str(), p.want.name.as_str())).collect();
        assert_eq!(shown, [("Exalted Orb", "Divine Orb"), ("Chaos Orb", "Exalted Orb")]);
    }
}

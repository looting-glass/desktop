//! The rarity a search asks for, picked from the overlay's Rarity list.

use crate::item::Rarity;
use crate::named_enum::named_enum;
use serde::Serialize;

/// The rarity a search asks for. Serialized as its [name](Self::name), which the overlay lists as
/// is ("Rarity: rare").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(into = "&'static str")]
pub enum RaritySearch {
    Any,
    NonUnique,
    Normal,
    Magic,
    Rare,
    Unique,
}

named_enum!(RaritySearch, "rarity search", {
    Any => "any",
    NonUnique => "non-unique",
    Normal => "normal",
    Magic => "magic",
    Rare => "rare",
    Unique => "unique",
});

impl RaritySearch {
    /// Items of `rarity` only, or `None` for items sold by name (currency, gems, divination
    /// cards), which have no rarity to search.
    pub fn of(rarity: Rarity) -> Option<Self> {
        match rarity {
            Rarity::Normal => Some(Self::Normal),
            Rarity::Magic => Some(Self::Magic),
            Rarity::Rare => Some(Self::Rare),
            Rarity::Unique => Some(Self::Unique),
            Rarity::Currency | Rarity::Gem | Rarity::DivinationCard | Rarity::Other => None,
        }
    }

    /// The trade API's `rarity` option, or `None` to leave the filter out.
    pub(super) fn option(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::NonUnique => Some("nonunique"),
            Self::Normal => Some("normal"),
            Self::Magic => Some("magic"),
            Self::Rare => Some("rare"),
            Self::Unique => Some("unique"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Rarity;

    #[test]
    fn an_item_starts_at_its_own_rarity() {
        use RaritySearch::*;
        let starts = [Rarity::Normal, Rarity::Magic, Rarity::Rare, Rarity::Unique].map(RaritySearch::of);
        assert_eq!(starts, [Some(Normal), Some(Magic), Some(Rare), Some(Unique)]);
    }

    #[test]
    fn items_sold_by_name_have_no_rarity_to_search() {
        for rarity in [Rarity::Currency, Rarity::Gem, Rarity::DivinationCard, Rarity::Other] {
            assert_eq!(RaritySearch::of(rarity), None, "{rarity:?}");
        }
    }

    #[test]
    fn sends_the_trade_sites_rarity_option() {
        use RaritySearch::*;
        let sent = RaritySearch::ALL.map(RaritySearch::option);
        // As both trade sites' `/data/filters` list them (`type_filters` → `rarity`).
        assert_eq!(sent, [None, Some("nonunique"), Some("normal"), Some("magic"), Some("rare"), Some("unique")]);
        assert_eq!(RaritySearch::ALL, [Any, NonUnique, Normal, Magic, Rare, Unique], "the order the overlay lists them in");
    }

    #[test]
    fn goes_by_its_name() {
        for (searched, name) in [(RaritySearch::Any, "\"any\""), (RaritySearch::NonUnique, "\"non-unique\"")] {
            assert_eq!(serde_json::to_string(&searched).unwrap(), name);
            assert_eq!(searched.name().parse::<RaritySearch>().unwrap(), searched);
        }
        assert!("Rare".parse::<RaritySearch>().is_err(), "names are lowercase");
    }
}

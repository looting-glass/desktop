//! What a search filter filters on, as the overlay's spec stores it: `prop:ar` for an item
//! property, `explicit.stat_3299347043` for a trade stat, and so on. `build_query` turns each
//! kind into its part of the trade API's query.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", from = "String")]
pub enum FilterId {
    /// One of the item's own filters, `key` in the trade API's terms (`prop:ar`).
    Item(ItemFilter, String),
    /// A trade stat searched by one of its options, such as a cluster jewel's passive count
    /// (`enchant.stat_3948993189|13`).
    StatOption { stat: String, option: String },
    /// A trade stat searched by its value (`explicit.stat_3299347043`).
    Stat(String),
}

/// The kinds of an item's own filters, each stored with its prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemFilter {
    /// A property in the trade API's equipment, armour or weapon filters (`prop:ar`).
    Property,
    /// A gem's level or quality, or an item level (`misc:ilvl`).
    Misc,
    /// A map's or waystone's tier (`map:map_tier`).
    Map,
    /// PoE 1 links and sockets (`socket:links`).
    Socket,
    /// A special item, searched as yes or no (`flag:fractured_item`).
    Flag,
}

impl ItemFilter {
    const ALL: [Self; 5] = [Self::Property, Self::Misc, Self::Map, Self::Socket, Self::Flag];

    /// This kind's filter on `key` (`ItemFilter::Property.id("ar")`).
    pub fn id(self, key: impl Into<String>) -> FilterId {
        FilterId::Item(self, key.into())
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::Property => "prop",
            Self::Misc => "misc",
            Self::Map => "map",
            Self::Socket => "socket",
            Self::Flag => "flag",
        }
    }
}

impl From<&str> for FilterId {
    fn from(name: &str) -> Self {
        // Trade stat ids have no colon ("explicit.stat_3299347043"), so a known prefix before
        // one is an item filter.
        let item = name.split_once(':').and_then(|(prefix, key)| Some((ItemFilter::ALL.into_iter().find(|f| f.prefix() == prefix)?, key)));
        if let Some((filter, key)) = item {
            return Self::Item(filter, key.into());
        }
        match name.split_once('|') {
            Some((stat, option)) => Self::StatOption { stat: stat.into(), option: option.into() },
            None => Self::Stat(name.into()),
        }
    }
}

impl From<String> for FilterId {
    fn from(name: String) -> Self {
        Self::from(name.as_str())
    }
}

impl fmt::Display for FilterId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Item(filter, key) => write!(f, "{}:{key}", filter.prefix()),
            Self::StatOption { stat, option } => write!(f, "{stat}|{option}"),
            Self::Stat(stat) => f.write_str(stat),
        }
    }
}

impl From<FilterId> for String {
    fn from(id: FilterId) -> Self {
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_keep_the_names_the_spec_stores() {
        let names = [
            "prop:ar",
            "misc:gem_level",
            "map:map_tier",
            "socket:links",
            "flag:fractured_item",
            "enchant.stat_3948993189|13",
            "explicit.stat_3299347043",
            "pseudo.pseudo_total_life",
        ];
        let ids = names.map(FilterId::from);
        assert_eq!(
            ids,
            [
                FilterId::Item(ItemFilter::Property, "ar".into()),
                FilterId::Item(ItemFilter::Misc, "gem_level".into()),
                FilterId::Item(ItemFilter::Map, "map_tier".into()),
                FilterId::Item(ItemFilter::Socket, "links".into()),
                FilterId::Item(ItemFilter::Flag, "fractured_item".into()),
                FilterId::StatOption { stat: "enchant.stat_3948993189".into(), option: "13".into() },
                FilterId::Stat("explicit.stat_3299347043".into()),
                FilterId::Stat("pseudo.pseudo_total_life".into()),
            ]
        );
        assert_eq!(ids.map(|id| id.to_string()), names);
    }

    #[test]
    fn odd_ids_come_back_as_they_were() {
        for name in ["a|b|c", "prop:a:b", "unknown:key", "prop:", ""] {
            assert_eq!(FilterId::from(name).to_string(), name);
        }
        assert_eq!(FilterId::from("unknown:key"), FilterId::Stat("unknown:key".into()));
    }

    #[test]
    fn ids_go_to_and_from_json_as_their_names() {
        let id = FilterId::Item(ItemFilter::Socket, "links".into());
        assert_eq!(serde_json::to_string(&id).unwrap(), r#""socket:links""#);
        assert_eq!(serde_json::from_str::<FilterId>(r#""socket:links""#).unwrap(), id);
    }
}

//! Whether a search asks for items in a state such as corrupted or identified, from an overlay
//! option that cycles through any, no and yes.

use crate::named_enum::named_enum;
use serde::Serialize;

/// Whether a search asks for items in a state such as corrupted or identified. Serialized as its
/// [name](Self::name), which the overlay shows as is ("Corrupted: any").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(into = "&'static str")]
pub enum StateSearch {
    Any,
    No,
    Yes,
}

named_enum!(StateSearch, "state search", { Any => "any", No => "no", Yes => "yes" });

impl StateSearch {
    /// Only items that are in the state if `in_state`, and only items that aren't otherwise.
    pub fn matching(in_state: bool) -> Self {
        if in_state { Self::Yes } else { Self::No }
    }

    /// The one a click on the overlay's option moves to: any → no → yes → any. An option that
    /// starts at yes goes round the same way: yes → any → no.
    pub fn next(self) -> Self {
        match self {
            Self::Any => Self::No,
            Self::No => Self::Yes,
            Self::Yes => Self::Any,
        }
    }

    /// Whether a listed item has to be in the state, or `None` for either.
    pub(super) fn required(self) -> Option<bool> {
        match self {
            Self::Any => None,
            Self::No => Some(false),
            Self::Yes => Some(true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use StateSearch::*;

    /// The states a click after click on an option shows, from `start`.
    fn cycle_from(start: StateSearch) -> [StateSearch; 3] {
        let mut searched = start;
        [(); 3].map(|()| {
            searched = searched.next();
            searched
        })
    }

    #[test]
    fn cycles_through_all_three_from_any_start() {
        assert_eq!(cycle_from(Any), [No, Yes, Any], "Corrupted, which starts at any");
        assert_eq!(cycle_from(No), [Yes, Any, No], "a clean unique's Corrupted, or an unidentified item's Identified");
        assert_eq!(cycle_from(Yes), [Any, No, Yes], "Identified, or a corrupted unique's Corrupted");
    }

    #[test]
    fn starts_at_the_items_own_state() {
        assert_eq!([StateSearch::matching(false), StateSearch::matching(true)], [No, Yes]);
    }

    #[test]
    fn requires_the_state_or_its_absence_or_neither() {
        assert_eq!([Any, No, Yes].map(StateSearch::required), [None, Some(false), Some(true)]);
    }

    #[test]
    fn goes_by_its_name() {
        for (searched, name) in [(Any, "\"any\""), (No, "\"no\""), (Yes, "\"yes\"")] {
            assert_eq!(serde_json::to_string(&searched).unwrap(), name);
            assert_eq!(searched.name().parse::<StateSearch>().unwrap(), searched);
        }
        assert!("maybe".parse::<StateSearch>().is_err());
        assert!("Any".parse::<StateSearch>().is_err(), "names are lowercase");
    }
}

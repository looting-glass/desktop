//! The spec the overlay shows, as the player edits it before searching again. Edits change it
//! and nothing is sent until Search is pressed: players go down the list setting several bounds,
//! and a request per edit would soon run into the trade API's rate limits.

use crate::config::ListingStatus;
use crate::named_enum::named_enum;
use crate::trade::{Filter, RaritySearch, Spec, StateSearch};

/// A filter's min or max.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Min,
    Max,
}

// Named as the overlay's bound fields are.
named_enum!(Bound, "bound", { Min => "min", Max => "max" });

impl Bound {
    fn of(self, filter: &mut Filter) -> &mut Option<f64> {
        match self {
            Bound::Min => &mut filter.min,
            Bound::Max => &mut filter.max,
        }
    }
}

/// A check's spec, with what the overlay's edits need to know: the status it started with, and
/// whether the listings shown are for it as it is.
#[derive(Debug, PartialEq)]
pub struct EditedSpec {
    spec: Spec,
    /// The listing status the check started with, which the Sellers option switches back to.
    start_status: ListingStatus,
    edits: Edits,
}

/// How the spec's edits stand against the listings shown and the last search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edits {
    /// None since the listings shown were found (or the search for it is still running).
    Listed,
    /// Edited since the listings shown were found, and the last search took the edits: its
    /// listings will be for the spec as it is.
    Searched,
    /// Edited since the last search took the spec, or since the listings shown with no search
    /// after.
    Unsearched,
}

impl EditedSpec {
    /// A newly checked item's spec, unedited.
    pub fn new(spec: Spec) -> EditedSpec {
        EditedSpec { start_status: spec.status, spec, edits: Edits::Listed }
    }

    /// The spec with its edits.
    pub fn spec(&self) -> &Spec {
        &self.spec
    }

    /// Edited since the listings shown were found.
    pub fn edited(&self) -> bool {
        self.edits != Edits::Listed
    }

    /// The spec as it is now, for a search. Edits from here on are newer than its listings.
    pub fn searched(&mut self) -> Spec {
        if self.edits == Edits::Unsearched {
            self.edits = Edits::Searched;
        }
        self.spec.clone()
    }

    /// The last search's listings are shown: unedited, unless it was edited after that search
    /// took the spec.
    pub fn listings_found(&mut self) {
        if self.edits == Edits::Searched {
            self.edits = Edits::Listed;
        }
    }

    /// Switch the filter in row `index` on or off. A row the spec doesn't have (from a stale row
    /// on screen) changes nothing, as for every edit of a filter.
    pub fn toggle_filter(&mut self, index: usize) {
        self.edit_filter(index, |filter| {
            filter.enabled = !filter.enabled;
            true
        });
    }

    /// Typing a new min or max turns the filter on: a bound you set is one you want searched. An
    /// edit that ends with the same value (clicking into a field and out again) changes nothing,
    /// and so does one that isn't a number.
    pub fn set_bound(&mut self, index: usize, bound: Bound, value: f64) {
        self.edit_filter(index, |filter| {
            if !value.is_finite() {
                return false;
            }
            let changed = bound.of(filter).replace(value) != Some(value);
            filter.enabled |= changed;
            changed
        });
    }

    /// No min or no max; the filter stays on or off as it was.
    pub fn clear_bound(&mut self, index: usize, bound: Bound) {
        self.edit_filter(index, |filter| bound.of(filter).take().is_some());
    }

    /// Search the exact base, or the whole item category.
    pub fn toggle_base(&mut self) {
        self.edit(|spec| spec.use_base = !spec.use_base);
    }

    /// Spread the filters at twice the player's tolerance, for when too few listings show, and back
    /// again. Bounds the player typed stay as they typed them.
    pub fn toggle_widened(&mut self) {
        self.edit(|spec| {
            spec.widened = !spec.widened;
            let respread = if spec.widened { Filter::widen } else { Filter::narrow };
            let tolerance = spec.stat_tolerance;
            spec.filters.iter_mut().for_each(|filter| respread(filter, tolerance));
        });
    }

    /// Search the next corrupted state: any, no, yes, and round again.
    pub fn step_corrupted_search(&mut self) {
        self.edit(|spec| spec.search_corrupted = spec.search_corrupted.next());
    }

    /// Search the next identified state: yes, any, no, and round again from where the check
    /// started. Only items that can be unidentified offer it.
    pub fn step_identified_search(&mut self) {
        self.edit(|spec| spec.search_identified = spec.search_identified.map(StateSearch::next));
    }

    /// Search `rarity`, picked from the overlay's list; only items with a rarity offer one.
    pub fn choose_rarity(&mut self, rarity: RaritySearch) {
        self.edit(|spec| spec.search_rarity = Some(rarity));
    }

    /// Any seller, for when too few listings show, and back. A check that started with any seller
    /// comes back to the default.
    pub fn toggle_sellers(&mut self) {
        let next = match (self.spec.status, self.start_status) {
            (ListingStatus::Any, ListingStatus::Any) => ListingStatus::default(),
            (ListingStatus::Any, start) => start,
            _ => ListingStatus::Any,
        };
        self.edit(|spec| spec.status = next);
    }

    fn edit(&mut self, change: impl FnOnce(&mut Spec)) {
        change(&mut self.spec);
        self.mark_edited();
    }

    fn mark_edited(&mut self) {
        self.edits = Edits::Unsearched;
    }

    /// Change the filter in row `index` with `change`, which says whether it changed anything.
    fn edit_filter(&mut self, index: usize, change: impl FnOnce(&mut Filter) -> bool) {
        if let Some(filter) = self.spec.filters.get_mut(index)
            && change(filter)
        {
            self.mark_edited();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::trade::ItemType;
    use crate::trade::{Comparison, FilterId, Spread};

    /// A mod's filter spread around `roll` at 10%, as the check's settings below have it.
    fn filter(stat: &str, label: &str, enabled: bool, roll: f64, min: f64, max: f64) -> Filter {
        Filter {
            id: FilterId::Stat(stat.into()),
            label: label.into(),
            tag: "explicit".into(),
            enabled,
            min: Some(min),
            max: Some(max),
            tier: None,
            range: None,
            roll: None,
            comparison: Comparison::Range,
            spread: Some(Spread::Roll { value: roll, tier_min: None, capped: true }),
        }
    }

    /// A rare's spec as `trade::prepare` makes it, cut down to what the edits touch.
    fn checked(status: ListingStatus) -> Spec {
        Spec {
            game: Game::Poe1,
            league: "Standard".into(),
            status,
            name: None,
            base: Some(ItemType::named("Slink Boots")),
            use_base: false,
            category: Some("armour.boots".into()),
            corrupted: false,
            search_corrupted: StateSearch::Any,
            search_rarity: Some(RaritySearch::Rare),
            search_identified: Some(StateSearch::Yes),
            class: "Boots".into(),
            item_level: Some(84),
            filters: vec![
                filter("explicit.stat_3299347043", "+52 to maximum Life", true, 52.0, 46.0, 58.0),
                filter("explicit.stat_4220027924", "+31% to Cold Resistance", false, 31.0, 27.0, 35.0),
            ],
            suggest_price: true,
            stat_tolerance: 10,
            widened: false,
        }
    }

    fn edited() -> EditedSpec {
        EditedSpec::new(checked(ListingStatus::Securable))
    }

    #[test]
    fn a_new_check_is_unedited_and_a_toggled_filter_edits_it() {
        let mut spec = edited();
        assert!(!spec.edited());
        spec.toggle_filter(1);
        assert!(spec.spec().filters[1].enabled);
        assert!(spec.edited());
    }

    #[test]
    fn widen_spreads_every_filter_further_and_back_whether_it_is_on_or_not() {
        let mut spec = edited();
        spec.toggle_widened();
        let bounds = |spec: &EditedSpec| spec.spec().filters.iter().map(|f| (f.enabled, f.min, f.max)).collect::<Vec<_>>();
        assert!(spec.spec().widened);
        assert_eq!(bounds(&spec), [(true, Some(41.0), Some(63.0)), (false, Some(24.0), Some(38.0))], "20% either side");
        assert!(spec.edited(), "an edit like any other: Search sends it");
        spec.toggle_widened();
        assert_eq!(spec.spec(), &checked(ListingStatus::Securable), "back to the bounds it started with");
    }

    #[test]
    fn widen_keeps_a_bound_the_player_typed() {
        let mut spec = edited();
        spec.set_bound(0, Bound::Min, 50.0);
        spec.toggle_widened();
        let life = &spec.spec().filters[0];
        assert_eq!((life.min, life.max), (Some(50.0), Some(63.0)));
    }

    #[test]
    fn a_row_the_spec_does_not_have_changes_nothing() {
        let mut spec = edited();
        spec.toggle_filter(2);
        assert_eq!(spec.spec(), &checked(ListingStatus::Securable));
        assert!(!spec.edited());
    }

    #[test]
    fn a_new_bound_turns_its_filter_on() {
        let mut spec = edited();
        spec.set_bound(1, Bound::Min, 30.0);
        let cold = &spec.spec().filters[1];
        assert_eq!((cold.enabled, cold.min, cold.max), (true, Some(30.0), Some(35.0)));
        assert!(spec.edited());
    }

    #[test]
    fn a_bound_set_to_the_value_it_has_is_no_edit() {
        // Clicking into a field and out again.
        let mut spec = edited();
        spec.set_bound(1, Bound::Min, 27.0);
        assert_eq!(spec.spec(), &checked(ListingStatus::Securable));
        assert!(!spec.edited());
    }

    #[test]
    fn a_cleared_bound_leaves_its_filter_as_it_was() {
        let mut spec = edited();
        spec.clear_bound(1, Bound::Min);
        let cold = &spec.spec().filters[1];
        assert_eq!((cold.enabled, cold.min, cold.max), (false, None, Some(35.0)));
        assert!(spec.edited());
    }

    #[test]
    fn clearing_a_bound_that_is_not_set_is_no_edit() {
        let mut no_max = checked(ListingStatus::Securable);
        no_max.filters[1].max = None;
        let mut spec = EditedSpec::new(no_max.clone());
        spec.clear_bound(1, Bound::Max);
        assert_eq!(spec.spec(), &no_max);
        assert!(!spec.edited());
    }

    #[test]
    fn the_base_toggles() {
        let mut spec = edited();
        spec.toggle_base();
        assert!(spec.spec().use_base);
        assert!(spec.edited());
        spec.toggle_base();
        assert!(!spec.spec().use_base);
    }

    #[test]
    fn the_corrupted_search_steps_to_the_next_state() {
        let mut spec = edited();
        spec.step_corrupted_search();
        assert_eq!(spec.spec().search_corrupted, StateSearch::No);
        assert!(spec.edited());
    }

    #[test]
    fn the_identified_search_steps_to_the_next_state() {
        let mut spec = edited();
        spec.step_identified_search();
        assert_eq!(spec.spec().search_identified, Some(StateSearch::Any));
        assert!(spec.edited());
    }

    /// The statuses the Sellers option goes through from a check that started with `start`.
    fn sellers_after_clicks(start: ListingStatus) -> [ListingStatus; 3] {
        let mut spec = EditedSpec::new(checked(start));
        [(); 3].map(|()| {
            spec.toggle_sellers();
            spec.spec().status
        })
    }

    #[test]
    fn sellers_switch_to_any_and_back_to_the_status_the_check_started_with() {
        use ListingStatus::*;
        assert_eq!(sellers_after_clicks(Securable), [Any, Securable, Any]);
        assert_eq!(sellers_after_clicks(Available), [Any, Available, Any]);
    }

    #[test]
    fn sellers_from_a_check_that_started_with_any_switch_to_the_default() {
        use ListingStatus::*;
        assert_eq!(sellers_after_clicks(Any), [Securable, Any, Securable]);
    }

    #[test]
    fn a_bound_that_is_not_a_number_is_no_edit() {
        // It would never equal itself, and the spec wouldn't serialize for the overlay.
        let mut spec = edited();
        spec.set_bound(1, Bound::Min, f64::NAN);
        spec.set_bound(1, Bound::Max, f64::INFINITY);
        assert_eq!(spec.spec(), &checked(ListingStatus::Securable));
        assert!(!spec.edited());
    }
}

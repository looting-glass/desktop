//! What the overlay shows for the item checked last, built here as plain data and handed to QML
//! whole by `overlay.rs`. Each step of a check (a new item, its search, a failure) is a change to
//! the view, so none can leave a field from the item before behind.

use crate::check::Ticket;
use crate::config::ListingStatus;
use crate::edited_spec::EditedSpec;
use crate::exchange::Exchange;
use crate::filter_row::FilterRow;
use crate::item_pane::{ItemPane, PaneMod, mod_lines};
use crate::mapcheck::MapCheck;
use crate::named_enum::named_enum;
use crate::trade::{Filter, Listing, RaritySearch, Spec, StateSearch, widened_tolerance};
use serde::Serialize;

/// Which part of a check the overlay is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayState {
    /// Looking up the item or its listings. Also the view before the first check, which isn't on
    /// screen.
    #[default]
    Loading,
    /// The filters are made and no search has run (`trade.auto_search` off): Search sends the
    /// first.
    Ready,
    /// The check failed, or there was no item to check.
    Error,
    /// The listings are in.
    Result,
    /// A search with other filters failed; the item and what was found before stay.
    SearchError,
}

// Named as the overlay's QML compares `overlayState`.
named_enum!(OverlayState, "overlay state", { Loading => "loading", Ready => "ready", Error => "error", Result => "result", SearchError => "searchError" });

/// The overlay's item, its search and its prices.
#[derive(Debug, PartialEq, Default)]
pub struct OverlayView {
    /// The price check this is the view of; none without an item.
    pub check: Option<Ticket>,
    pub state: OverlayState,
    /// The error, or how many listings matched.
    pub message: String,
    pub title: String,
    /// The map check, for a map or waystone.
    pub map_info: Option<MapCheck>,
    /// The search's filters, once they're made, as the player edited them.
    pub spec: Option<EditedSpec>,
    /// The item's wiki or poedb page.
    pub info_url: String,
    pub ninja: String,
    pub ninja_detail: String,
    /// The bulk exchange's asking prices, for what's traded there.
    pub exchange: Option<Exchange>,
    /// The listings the search found, cheapest first.
    pub listings: Vec<Listing>,
    /// The listing whose item the pane beside the listings shows, by its row; none for no pane.
    pub open_listing: Option<usize>,
    pub trade_url: String,
    pub suggestion: String,
}

/// The spec's single values, which the overlay reads as JSON; its filters are rows of the
/// `SearchFilters` model.
#[derive(Debug, Serialize)]
struct SpecValues<'a> {
    class: &'a str,
    base: Option<&'a str>,
    use_base: bool,
    category: Option<&'a str>,
    item_level: Option<u32>,
    corrupted: bool,
    search_corrupted: StateSearch,
    search_rarity: Option<RaritySearch>,
    /// Left out for items that are never unidentified, which show no Identified option.
    #[serde(skip_serializing_if = "Option::is_none")]
    search_identified: Option<StateSearch>,
    status: ListingStatus,
    stat_tolerance: u32,
    /// The tolerance Widen spreads at.
    widened_tolerance: u32,
    widened: bool,
    /// Widen has something to spread: off for an item with only yes/no filters and counts, and
    /// at a tolerance of 0, which twice is still 0.
    can_widen: bool,
}

impl<'a> From<&'a Spec> for SpecValues<'a> {
    fn from(spec: &'a Spec) -> Self {
        SpecValues {
            class: &spec.class,
            base: spec.base.as_ref().map(|base| base.name.as_str()),
            use_base: spec.use_base,
            category: spec.category.as_deref(),
            item_level: spec.item_level,
            corrupted: spec.corrupted,
            search_corrupted: spec.search_corrupted,
            search_rarity: spec.search_rarity,
            search_identified: spec.search_identified,
            status: spec.status,
            stat_tolerance: spec.stat_tolerance,
            widened_tolerance: widened_tolerance(spec.stat_tolerance),
            widened: spec.widened,
            can_widen: spec.stat_tolerance > 0 && spec.filters.iter().any(|filter| filter.spread.is_some()),
        }
    }
}

/// The view's values as the overlay reads them, JSON.
#[derive(Debug, PartialEq)]
pub struct OverlayJson {
    pub spec: String,
    pub map_info: String,
    pub exchange: String,
    /// The open listing's item, above its mods (`ItemPane`).
    pub item_pane: String,
}

impl OverlayView {
    /// A newly copied item, called `title`, with its map check, while it's looked up.
    pub fn checking(title: String, map_info: Option<MapCheck>) -> OverlayView {
        OverlayView { state: OverlayState::Loading, title, map_info, ..OverlayView::default() }
    }

    /// `message` with no item: there was none to check (nothing copied, or not an item). The
    /// previous check's item would read as if the error were about it.
    pub fn no_item(message: String) -> OverlayView {
        OverlayView { state: OverlayState::Error, message, ..OverlayView::default() }
    }

    /// The check failed with `message`: the item stays, its search and what came of it go.
    pub fn fail(&mut self, message: String) {
        self.state = OverlayState::Error;
        self.message = message;
        self.listings.clear();
        self.open_listing = None;
        self.trade_url.clear();
        self.suggestion.clear();
    }

    /// The filters for `spec` are made, and wait for the player to press Search.
    pub fn filters_ready(&mut self, spec: EditedSpec) {
        self.state = OverlayState::Ready;
        self.spec = Some(spec);
    }

    /// A search starts. The suggestion was for the filters before.
    pub fn start_search(&mut self) {
        self.state = OverlayState::Loading;
        self.suggestion.clear();
    }

    /// The search found `total` listings, the first of them `listings`, on the trade site at
    /// `trade_url`.
    pub fn found(&mut self, listings: Vec<Listing>, total: u64, trade_url: String) {
        self.state = OverlayState::Result;
        self.message = format!("Matched: {total}");
        self.listings = listings;
        self.open_listing = None;
        self.trade_url = trade_url;
        if let Some(spec) = &mut self.spec {
            spec.listings_found();
        }
    }

    /// The listing in `row` was clicked: its item opens in the pane, in place of the one there,
    /// and the open listing clicked again closes it.
    pub fn click_listing(&mut self, row: usize) {
        self.open_listing = (self.open_listing != Some(row) && row < self.listings.len()).then_some(row);
    }

    /// The pane was closed.
    pub fn close_listing(&mut self) {
        self.open_listing = None;
    }

    /// The listing open in the pane, if one is.
    fn opened_listing(&self) -> Option<&Listing> {
        self.listings.get(self.open_listing?)
    }

    /// The pane's header and properties for the open listing, if one is.
    fn item_pane(&self) -> Option<ItemPane<'_>> {
        Some(ItemPane::new(self.opened_listing()?, self.open_listing?, self.listings.len(), self.filters()))
    }

    /// The mod lines of the open listing's item, against the search's filters; none with no
    /// listing open.
    pub fn pane_mods(&self) -> Vec<PaneMod> {
        self.opened_listing().map(|listing| mod_lines(&listing.item, self.filters())).unwrap_or_default()
    }

    /// The filters of the search as it stands, edits included.
    fn filters(&self) -> &[Filter] {
        self.spec.as_ref().map(|spec| spec.spec().filters.as_slice()).unwrap_or_default()
    }

    /// The search failed with `message`; what the one before found stays.
    pub fn fail_search(&mut self, message: String) {
        self.state = OverlayState::SearchError;
        self.message = message;
    }

    /// The filters were edited since the listings shown were found.
    pub fn edited(&self) -> bool {
        self.spec.as_ref().is_some_and(EditedSpec::edited)
    }

    /// Search was pressed: the spec to search for, if there is one. Edits from now on are newer
    /// than what that search finds.
    pub fn search(&mut self) -> Option<Spec> {
        self.spec.as_mut().map(EditedSpec::searched)
    }

    /// The rows of the spec's filters, none without a spec.
    pub fn filter_rows(&self) -> Vec<FilterRow> {
        self.spec.as_ref().map(|spec| FilterRow::list(&spec.spec().filters)).unwrap_or_default()
    }

    /// The values as JSON for the overlay, which reads one that isn't there as empty.
    pub fn json(&self) -> OverlayJson {
        OverlayJson {
            spec: json_or_empty(self.spec.as_ref().map(|spec| SpecValues::from(spec.spec())).as_ref()),
            map_info: json_or_empty(self.map_info.as_ref()),
            exchange: json_or_empty(self.exchange.as_ref()),
            item_pane: json_or_empty(self.item_pane().as_ref()),
        }
    }
}

fn json_or_empty(value: Option<&impl Serialize>) -> String {
    value.map(|v| serde_json::to_string(v).unwrap_or_default()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Game, ListingStatus, MapMarks};
    use crate::item::parse;
    use crate::trade::{ItemType, RaritySearch, StateSearch};

    fn spec() -> Spec {
        Spec {
            game: Game::Poe1,
            league: "Standard".into(),
            status: ListingStatus::Securable,
            name: None,
            base: Some(ItemType::named("Strand Map")),
            use_base: false,
            category: Some("map".into()),
            corrupted: false,
            search_corrupted: StateSearch::Any,
            search_rarity: Some(RaritySearch::Rare),
            search_identified: Some(StateSearch::Yes),
            class: "Maps".into(),
            item_level: Some(81),
            filters: Vec::new(),
            suggest_price: true,
            stat_tolerance: 20,
            widened: false,
        }
    }

    fn listing() -> Listing {
        Listing {
            price: "12 chaos".into(),
            seller: "Seller".into(),
            age: "3h".into(),
            item: crate::trade::ListedItem { item_level: Some(81), ..Default::default() },
            stale: false,
            asking: None,
        }
    }

    fn exchange() -> Exchange {
        Exchange {
            offers: Vec::new(),
            best: "11 chaos".into(),
            total: 4,
            url: "https://www.pathofexile.com/trade/exchange/Standard/abc".into(),
        }
    }

    /// What the overlay shows after a check of a map that found listings and market prices.
    fn checked() -> OverlayView {
        let mut view = OverlayView::checking("Strand Map".into(), None);
        view.info_url = "https://www.poewiki.net/wiki/Strand_Map".into();
        view.spec = Some(EditedSpec::new(spec()));
        view.ninja = "12 chaos".into();
        view.exchange = Some(exchange());
        view.found(vec![listing()], 40, "https://www.pathofexile.com/trade/search/Standard/abc".into());
        view.suggestion = "List at about 11 chaos".into();
        view
    }

    #[test]
    fn a_new_item_starts_from_nothing_but_its_name_and_map_check() {
        let view = OverlayView::checking("Strand Map".into(), None);
        assert_eq!(view, OverlayView { state: OverlayState::Loading, title: "Strand Map".into(), ..OverlayView::default() });
    }

    #[test]
    fn filters_made_without_a_search_wait_for_search() {
        let mut view = OverlayView::checking("Strand Map".into(), None);
        view.ninja = "12 chaos".into();
        view.filters_ready(EditedSpec::new(spec()));
        assert_eq!(view.state, OverlayState::Ready);
        assert_eq!(view.ninja, "12 chaos", "the market prices came in meanwhile");
        assert!(!view.edited(), "nothing was searched to edit since");
        assert_eq!(view.search(), Some(spec()), "Search sends the filters shown");
        view.start_search();
        assert_eq!(view.state, OverlayState::Loading);
    }

    #[test]
    fn with_no_item_nothing_of_the_last_one_is_left() {
        let view = OverlayView::no_item("The clipboard does not contain a Path of Exile item.".into());
        assert_eq!(
            view,
            OverlayView {
                state: OverlayState::Error,
                message: "The clipboard does not contain a Path of Exile item.".into(),
                ..OverlayView::default()
            }
        );
    }

    #[test]
    fn a_failed_check_keeps_the_item_and_drops_its_search() {
        let mut view = checked();
        view.fail("Failed to load trade data".into());
        let item = checked();
        assert_eq!(
            view,
            OverlayView {
                state: OverlayState::Error,
                message: "Failed to load trade data".into(),
                listings: Vec::new(),
                trade_url: String::new(),
                suggestion: String::new(),
                ..item
            }
        );
    }

    #[test]
    fn a_search_drops_the_suggestion_for_the_filters_before() {
        let mut view = checked();
        view.start_search();
        assert_eq!(view, OverlayView { state: OverlayState::Loading, suggestion: String::new(), ..checked() });
    }

    #[test]
    fn found_listings_say_how_many_matched() {
        let mut view = OverlayView::checking("Strand Map".into(), None);
        view.found(vec![listing()], 40, "https://trade/abc".into());
        assert_eq!(
            (view.state, view.message.as_str(), view.listings.len(), view.trade_url.as_str()),
            (OverlayState::Result, "Matched: 40", 1, "https://trade/abc")
        );
    }

    #[test]
    fn a_failed_search_keeps_what_was_found_before() {
        let mut view = checked();
        view.fail_search("Rate limited".into());
        assert_eq!(view, OverlayView { state: OverlayState::SearchError, message: "Rate limited".into(), ..checked() });
    }

    /// `checked()` with its base toggled in the overlay.
    fn edited() -> OverlayView {
        let mut view = checked();
        view.spec.as_mut().unwrap().toggle_base();
        view
    }

    #[test]
    fn a_new_item_is_unedited_through_its_first_search() {
        let mut view = OverlayView::checking("Strand Map".into(), None);
        assert!(!view.edited());
        view.spec = Some(EditedSpec::new(spec()));
        view.start_search();
        view.found(vec![listing()], 40, "https://trade/abc".into());
        assert!(!view.edited());
    }

    #[test]
    fn an_edit_stays_until_a_search_for_it_finds_listings() {
        let mut view = edited();
        assert!(view.edited());
        let searched = view.search().unwrap();
        assert!(searched.use_base, "the search is for the edited spec");
        view.start_search();
        assert!(view.edited(), "the old listings are still on screen");
        view.found(vec![listing()], 12, "https://trade/def".into());
        assert!(!view.edited(), "the listings are for these filters now");
    }

    #[test]
    fn a_failed_search_leaves_it_edited() {
        let mut view = edited();
        view.search();
        view.start_search();
        view.fail_search("Rate limited".into());
        assert!(view.edited(), "the listings on screen are for the filters before");
    }

    #[test]
    fn an_edit_during_a_search_stays_edited() {
        let mut view = edited();
        view.search();
        view.start_search();
        view.spec.as_mut().unwrap().step_corrupted_search();
        view.found(vec![listing()], 12, "https://trade/def".into());
        assert!(view.edited(), "the listings are for the filters before that edit");
    }

    #[test]
    fn a_new_item_drops_the_edits_not_searched() {
        let view = edited();
        assert!(view.edited());
        assert!(!OverlayView::checking("Strand Map".into(), None).edited());
    }

    #[test]
    fn states_have_the_names_the_overlay_compares() {
        let names = [OverlayState::Loading, OverlayState::Ready, OverlayState::Error, OverlayState::Result, OverlayState::SearchError]
            .map(OverlayState::name);
        assert_eq!(names, ["loading", "ready", "error", "result", "searchError"]);
    }

    #[test]
    fn the_overlay_reads_nothing_as_empty_and_shows_no_listings() {
        let view = OverlayView::default();
        let nothing = OverlayJson { spec: String::new(), map_info: String::new(), exchange: String::new(), item_pane: String::new() };
        assert_eq!(view.json(), nothing);
        assert_eq!(view.listings, []);
    }

    #[test]
    fn widen_is_offered_when_it_has_something_to_spread() {
        let can_widen = |spec: &Spec| serde_json::to_value(SpecValues::from(spec)).unwrap()["can_widen"].clone();
        let boots = crate::trade::tests::spec_for(include_str!("../dev/boots.txt"), Game::Poe1);
        assert_eq!(can_widen(&boots), true);
        assert_eq!(can_widen(&Spec { stat_tolerance: 0, ..boots }), false, "twice 0% is still 0%");
        assert_eq!(can_widen(&spec()), false, "no filters");
    }

    #[test]
    fn the_overlay_reads_each_value_as_its_json() {
        let mut view = checked();
        view.map_info = Some(MapCheck::new(&parse(include_str!("../dev/map.txt")).unwrap(), &MapMarks::default(), None));
        let json = view.json();
        assert_eq!(view.listings, [listing()]);
        assert_eq!(
            json.exchange,
            r#"{"offers":[],"best":"11 chaos","total":4,"url":"https://www.pathofexile.com/trade/exchange/Standard/abc"}"#
        );
        assert_eq!(
            json.spec,
            r#"{"class":"Maps","base":"Strand Map","use_base":false,"category":"map","item_level":81,"corrupted":false,"search_corrupted":"any","search_rarity":"rare","search_identified":"yes","status":"securable","stat_tolerance":20,"widened_tolerance":40,"widened":false,"can_widen":false}"#,
            "the filters are the SearchFilters model's rows"
        );
        assert!(json.map_info.starts_with(r#"{"class":"Maps","#) && json.map_info.ends_with(r#""search":null}"#), "{}", json.map_info);
    }

    #[test]
    fn items_that_are_never_unidentified_show_no_identified_option() {
        let currency = Spec { search_rarity: None, search_identified: None, ..spec() };
        let values = serde_json::to_value(SpecValues::from(&currency)).unwrap();
        assert_eq!(values.get("search_identified"), None);
    }

    fn with_listings(count: usize) -> OverlayView {
        let mut view = checked();
        view.found(vec![listing(); count], count as u64, "https://trade/abc".into());
        view
    }

    #[test]
    fn a_clicked_listing_opens_in_the_pane_and_another_takes_its_place() {
        let mut view = with_listings(3);
        assert_eq!(view.open_listing, None);
        view.click_listing(1);
        assert_eq!(view.open_listing, Some(1));
        view.click_listing(2);
        assert_eq!(view.open_listing, Some(2));
        assert!(view.json().item_pane.starts_with(r#"{"listing":"Listing 3 of 3 · "#), "{}", view.json().item_pane);
    }

    #[test]
    fn the_pane_closes_on_its_listing_clicked_again_or_on_close() {
        let mut view = with_listings(3);
        view.click_listing(1);
        view.click_listing(1);
        assert_eq!(view.open_listing, None, "clicked again");
        view.click_listing(1);
        view.close_listing();
        assert_eq!((view.open_listing, view.json().item_pane.as_str()), (None, ""));
    }

    #[test]
    fn new_listings_or_a_failed_check_close_the_pane() {
        let mut view = with_listings(3);
        view.click_listing(0);
        view.found(vec![listing()], 1, "https://trade/def".into());
        assert_eq!(view.open_listing, None, "a refined search's listings");
        view.click_listing(0);
        view.fail("The trade site is down".into());
        assert_eq!(view.open_listing, None);
    }

    #[test]
    fn a_new_price_check_starts_with_no_listing_open() {
        assert_eq!(OverlayView::checking("Slink Boots".into(), None).open_listing, None);
    }

    #[test]
    fn a_row_past_the_listings_opens_nothing() {
        let mut view = with_listings(2);
        view.click_listing(2);
        assert_eq!(view.open_listing, None);
    }
}

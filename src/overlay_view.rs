//! What the overlay shows for the item checked last, built here as plain data and handed to QML
//! whole by `overlay.rs`. Each step of a check (a new item, its search, a failure) is a change to
//! the view, so none can leave a field from the item before behind.

use crate::check::Ticket;

/// Which part of a check the overlay is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayState {
    /// Looking up the item or its listings. Also the view before the first check, which isn't on
    /// screen.
    #[default]
    Loading,
    /// The check failed, or there was no item to check.
    Error,
    /// The listings are in.
    Result,
    /// A search with other filters failed; the item and what was found before stay.
    SearchError,
}

impl OverlayState {
    /// The name the overlay's QML compares `overlayState` with.
    pub fn name(self) -> &'static str {
        match self {
            OverlayState::Loading => "loading",
            OverlayState::Error => "error",
            OverlayState::Result => "result",
            OverlayState::SearchError => "searchError",
        }
    }
}

/// The overlay's item, its search and its prices. JSON fields are as the overlay reads them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OverlayView {
    /// The price check this is the view of; none without an item.
    pub check: Option<Ticket>,
    pub state: OverlayState,
    /// The error, or how many listings matched.
    pub message: String,
    pub title: String,
    /// The map check (`map_check_ui`), JSON, or empty for an item that gets none.
    pub map_info: String,
    /// The search's filters (`trade::Spec`), JSON.
    pub spec: String,
    /// The item's wiki or poedb page.
    pub info_url: String,
    pub ninja: String,
    pub ninja_detail: String,
    /// The bulk exchange's asking prices (`exchange::Exchange`), JSON.
    pub exchange: String,
    /// The listings found (`trade::Listing`), a JSON array once an item is shown.
    pub listings: String,
    pub trade_url: String,
    pub suggestion: String,
    pub price_note: String,
}

const NO_LISTINGS: &str = "[]";

impl OverlayView {
    /// A newly copied item, called `title`, with its map check, while it's looked up.
    pub fn checking(title: String, map_info: String) -> OverlayView {
        OverlayView { state: OverlayState::Loading, title, map_info, listings: NO_LISTINGS.into(), ..OverlayView::default() }
    }

    /// `message` with no item: there was none to check (nothing copied, or not an item). The
    /// previous check's item would read as if the error were about it.
    pub fn no_item(message: String) -> OverlayView {
        OverlayView { state: OverlayState::Error, message, listings: NO_LISTINGS.into(), ..OverlayView::default() }
    }

    /// The check failed with `message`: the item stays, its search and what came of it go.
    pub fn fail(&mut self, message: String) {
        self.state = OverlayState::Error;
        self.message = message;
        self.listings = NO_LISTINGS.into();
        self.trade_url.clear();
        self.suggestion.clear();
        self.price_note.clear();
    }

    /// A search starts. The suggestion was for the filters before.
    pub fn start_search(&mut self) {
        self.state = OverlayState::Loading;
        self.suggestion.clear();
        self.price_note.clear();
    }

    /// The search found `total` listings, the first of them `listings`, on the trade site at
    /// `trade_url`.
    pub fn found(&mut self, listings: String, total: u64, trade_url: String) {
        self.state = OverlayState::Result;
        self.message = format!("Matched: {total}");
        self.listings = listings;
        self.trade_url = trade_url;
    }

    /// The search failed with `message`; what the one before found stays.
    pub fn fail_search(&mut self, message: String) {
        self.state = OverlayState::SearchError;
        self.message = message;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the overlay shows after a check of a map that found listings and market prices.
    fn checked() -> OverlayView {
        let mut view = OverlayView::checking("Strand Map".into(), "{\"mods\":[]}".into());
        view.info_url = "https://www.poewiki.net/wiki/Strand_Map".into();
        view.spec = "{\"filters\":[]}".into();
        view.ninja = "12 chaos".into();
        view.exchange = "{\"ask\":11}".into();
        view.found("[{\"price\":12}]".into(), 40, "https://www.pathofexile.com/trade/search/Standard/abc".into());
        view.suggestion = "11 chaos".into();
        view.price_note = "from 3 listings".into();
        view
    }

    #[test]
    fn a_new_item_starts_from_nothing_but_its_name_and_map_check() {
        let view = OverlayView::checking("Strand Map".into(), "{\"mods\":[]}".into());
        assert_eq!(
            view,
            OverlayView {
                state: OverlayState::Loading,
                title: "Strand Map".into(),
                map_info: "{\"mods\":[]}".into(),
                listings: "[]".into(),
                ..OverlayView::default()
            }
        );
    }

    #[test]
    fn with_no_item_nothing_of_the_last_one_is_left() {
        let view = OverlayView::no_item("The clipboard does not contain a Path of Exile item.".into());
        assert_eq!(
            view,
            OverlayView {
                state: OverlayState::Error,
                message: "The clipboard does not contain a Path of Exile item.".into(),
                listings: "[]".into(),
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
                listings: "[]".into(),
                trade_url: String::new(),
                suggestion: String::new(),
                price_note: String::new(),
                ..item
            }
        );
    }

    #[test]
    fn a_search_drops_the_suggestion_for_the_filters_before() {
        let mut view = checked();
        view.start_search();
        assert_eq!(view, OverlayView { state: OverlayState::Loading, suggestion: String::new(), price_note: String::new(), ..checked() });
    }

    #[test]
    fn found_listings_say_how_many_matched() {
        let mut view = OverlayView::checking("Strand Map".into(), String::new());
        view.found("[{\"price\":12}]".into(), 40, "https://trade/abc".into());
        assert_eq!((view.state, view.message.as_str(), view.listings.as_str(), view.trade_url.as_str()), (OverlayState::Result, "Matched: 40", "[{\"price\":12}]", "https://trade/abc"));
    }

    #[test]
    fn a_failed_search_keeps_what_was_found_before() {
        let mut view = checked();
        view.fail_search("Rate limited".into());
        assert_eq!(view, OverlayView { state: OverlayState::SearchError, message: "Rate limited".into(), ..checked() });
    }

    #[test]
    fn states_have_the_names_the_overlay_compares() {
        let names = [OverlayState::Loading, OverlayState::Error, OverlayState::Result, OverlayState::SearchError].map(OverlayState::name);
        assert_eq!(names, ["loading", "error", "result", "searchError"]);
    }
}

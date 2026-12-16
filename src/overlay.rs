//! The overlay's view on screen. Every change to what it shows about an item goes through here:
//! the `OverlayView` is changed and set on the QML Backend whole, on the Qt thread, so a field
//! can't be left from the item before. The Backend's setters skip a value that hasn't changed, so
//! QML hears only about the fields that did.

use crate::bridge::{q, qobject::Backend, ui};
use crate::check::Ticket;
use crate::edited_spec::EditedSpec;
use crate::filter_row::FilterRow;
use crate::item_pane::PaneMod;
use crate::overlay_lists::{FilterRowsChange, SentLists};
use crate::overlay_view::OverlayView;
use crate::trade::Listing;
use crate::{Event, listings_model, pane_mods_model, search_filters, send_event};
use std::cell::Cell;
use std::pin::Pin;
use std::sync::{LazyLock, Mutex};

/// The view as it's set on the Backend, and what its list models were sent of it. Changed only on
/// the Qt thread, in `ui`, so changes apply in the order they're made there.
static SHOWN: LazyLock<Mutex<Shown>> = LazyLock::new(Mutex::default);

#[derive(Default)]
struct Shown {
    view: OverlayView,
    lists: SentLists,
}

thread_local! {
    /// The view is being set on the Backend, on this (the Qt) thread, with `SHOWN` locked.
    static SETTING: Cell<bool> = const { Cell::new(false) };
}

/// Change the view and open the overlay with it.
pub fn show(change: impl FnOnce(&mut OverlayView) + Send + 'static) {
    show_if(|| true, change);
}

/// `show`, if `still_wanted` says so when it's the change's turn on the Qt thread. A check's
/// result asks there whether its item is still shown (`check::update_if`): a newer check's view is
/// set on that thread too, after the check started, so an older result can't land on it.
pub fn show_if(still_wanted: impl FnOnce() -> bool + Send + 'static, change: impl FnOnce(&mut OverlayView) + Send + 'static) {
    ui(|mut b| {
        if still_wanted() {
            set(b.as_mut(), change);
            if !b.overlay_visible() {
                log::info!("overlay opened");
            }
            b.set_overlay_visible(true);
        }
    });
}

/// Change the view, open or not, if `still_wanted` says so when it's the change's turn on the Qt
/// thread (see `show_if`).
pub fn update_if(still_wanted: impl FnOnce() -> bool + Send + 'static, change: impl FnOnce(&mut OverlayView) + Send + 'static) {
    ui(|b| {
        if still_wanted() {
            set(b, change);
        }
    });
}

// The next three are for the Backend's invokables, which QML calls on the Qt thread. They apply at
// once, so a Search pressed in the same moment as an edit (pressing it ends the min or max being
// typed) searches with it. QML can also call them while the view is being set, from a handler on
// a property set there: the search waiting for `overlay_state` to leave "loading", or a field that
// loses focus as its row goes. Then the view is locked, and the call is queued to run right after.

/// Change the view from the overlay: a listing opened or closed.
pub fn change(b: Pin<&mut Backend>, apply: impl FnOnce(&mut OverlayView) + Send + 'static) {
    if SETTING.get() {
        return ui(|b| change(b, apply));
    }
    set(b, apply);
}

/// Edit the spec the overlay shows, if it shows one.
pub fn edit(b: Pin<&mut Backend>, apply: impl FnOnce(&mut EditedSpec) + Send + 'static) {
    change(b, |view| {
        if let Some(spec) = &mut view.spec {
            apply(spec);
        }
    });
}

/// Search was pressed: search the spec the overlay shows, edits and all, for the check it's for.
/// Read on the Qt thread, where the view is set, so a check started since doesn't take them.
pub fn search(b: Pin<&mut Backend>) {
    if SETTING.get() {
        return ui(search);
    }
    let search = set(b, |view| {
        let check = view.check?;
        Some((view.search()?, check))
    });
    match search {
        Some((spec, check)) => send_event(Event::Search(spec, check)),
        None => log::error!("search from the overlay with no spec shown"),
    }
}

/// The listings the overlay shows.
pub fn shown_listings() -> Vec<Listing> {
    SHOWN.lock().unwrap().view.listings.clone()
}

/// The mod lines of the listing open in the item pane; none with no listing open.
pub fn shown_pane_mods() -> Vec<PaneMod> {
    SHOWN.lock().unwrap().view.pane_mods()
}

/// The rows of the filters the overlay shows.
pub fn shown_filter_rows() -> Vec<FilterRow> {
    SHOWN.lock().unwrap().view.filter_rows()
}

/// Change the view with `change` and set all of it on the Backend, returning what `change` does.
fn set<R>(mut b: Pin<&mut Backend>, change: impl FnOnce(&mut OverlayView) -> R) -> R {
    let _setting = Setting::start();
    let mut shown = SHOWN.lock().unwrap();
    let Shown { view, lists } = &mut *shown;
    let result = change(view);
    let lists = lists.send(view);
    b.as_mut().set_message(q(&view.message));
    b.as_mut().set_title(q(&view.title));
    // Serialized here, once per change, so the view holds the values themselves.
    let json = view.json();
    b.as_mut().set_map_info(q(json.map_info));
    b.as_mut().set_spec(q(json.spec));
    b.as_mut().set_edited(view.edited());
    // Queued, as the listings below are.
    match lists.filter_rows {
        Some(FilterRowsChange::Replace(rows)) => search_filters::replace(rows),
        Some(FilterRowsChange::Update(rows)) => search_filters::update(rows),
        None => {}
    }
    b.as_mut().set_check(view.check.map_or(0, Ticket::number));
    b.as_mut().set_info_url(q(&view.info_url));
    b.as_mut().set_ninja(q(&view.ninja));
    b.as_mut().set_ninja_detail(q(&view.ninja_detail));
    b.as_mut().set_exchange(q(json.exchange));
    // Queued, so the table's model hears of the listings one Qt event after these fields. Both
    // land before the next frame is drawn, which is soon enough.
    if let Some(listings) = lists.listings {
        listings_model::replace(listings);
    }
    if let Some(lines) = lists.pane_mods {
        pane_mods_model::replace(lines);
    }
    b.as_mut().set_item_pane(q(json.item_pane));
    b.as_mut().set_open_listing(view.open_listing.map_or(-1, crate::list_model::qt_count));
    b.as_mut().set_trade_url(q(&view.trade_url));
    b.as_mut().set_suggestion(q(&view.suggestion));
    b.as_mut().set_price_note(q(&view.price_note));
    // Last: QML acts on a new state (a result, a search waiting for the last one to finish) with
    // the fields that go with it.
    b.as_mut().set_overlay_state(q(view.state.name()));
    result
}

/// `SETTING` for as long as this lives.
struct Setting;

impl Setting {
    fn start() -> Setting {
        SETTING.set(true);
        Setting
    }
}

impl Drop for Setting {
    fn drop(&mut self) {
        SETTING.set(false);
    }
}

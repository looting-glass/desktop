//! The overlay's view on screen. Every change to what it shows about an item goes through here:
//! the `OverlayView` is changed and set on the QML Backend whole, on the Qt thread, so a field
//! can't be left from the item before. The Backend's setters skip a value that hasn't changed, so
//! QML hears only about the fields that did.

use crate::bridge::{q, qobject::Backend, ui};
use crate::check::Ticket;
use crate::edited_spec::EditedSpec;
use crate::listings_model;
use crate::overlay_view::OverlayView;
use crate::trade::{Listing, Spec};
use std::pin::Pin;
use std::sync::{LazyLock, Mutex};

/// The view as it's set on the Backend. Changed only on the Qt thread, in `ui`, so changes apply
/// in the order they're made there.
static SHOWN: LazyLock<Mutex<OverlayView>> = LazyLock::new(Mutex::default);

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

/// Edit the spec the overlay shows, if it shows one. For the Backend's invokables, which run on
/// the Qt thread already: the edit applies before they return, so a Search pressed in the same
/// moment (which ends the min or max being typed) searches with it.
pub fn edit(b: Pin<&mut Backend>, change: impl FnOnce(&mut EditedSpec)) {
    set(b, |view| {
        if let Some(spec) = &mut view.spec {
            change(spec);
        }
    });
}

/// Search was pressed: the spec the overlay shows, edits and all, and the check it's for.
/// Read on the Qt thread, where the view is set, so a check started since doesn't take them.
pub fn search(b: Pin<&mut Backend>) -> Option<(Spec, Ticket)> {
    set(b, |view| {
        let check = view.check?;
        Some((view.search()?, check))
    })
}

/// The listings the overlay shows.
pub fn shown_listings() -> Vec<Listing> {
    SHOWN.lock().unwrap().listings.clone()
}

fn set<R>(mut b: Pin<&mut Backend>, change: impl FnOnce(&mut OverlayView) -> R) -> R {
    let mut view = SHOWN.lock().unwrap();
    let listings_before = view.listings.clone();
    let result = change(&mut view);
    b.as_mut().set_message(q(&view.message));
    b.as_mut().set_title(q(&view.title));
    // Serialized here, once per change, so the view holds the values themselves.
    let json = view.json();
    b.as_mut().set_map_info(q(json.map_info));
    b.as_mut().set_check(view.check.map_or(0, Ticket::number));
    b.as_mut().set_spec(q(json.spec));
    b.as_mut().set_edited(view.edited());
    b.as_mut().set_info_url(q(&view.info_url));
    b.as_mut().set_ninja(q(&view.ninja));
    b.as_mut().set_ninja_detail(q(&view.ninja_detail));
    b.as_mut().set_exchange(q(json.exchange));
    // Queued, so the table's model hears of the listings one Qt event after these fields. Both
    // land before the next frame is drawn, which is soon enough.
    if view.listings != listings_before {
        listings_model::replace(view.listings.clone());
    }
    b.as_mut().set_trade_url(q(&view.trade_url));
    b.as_mut().set_suggestion(q(&view.suggestion));
    b.as_mut().set_price_note(q(&view.price_note));
    // Last: QML acts on a new state (a result, a search waiting for the last one to finish) with
    // the fields that go with it.
    b.as_mut().set_overlay_state(q(view.state.name()));
    result
}

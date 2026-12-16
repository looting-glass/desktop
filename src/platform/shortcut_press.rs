//! A global shortcut's press, handed from the desktop's shortcut backend to the app. Every press
//! is logged as it arrives, so a report can tell a press that never reached Looting Glass from one
//! that stopped later, on its way to the overlay.

use crate::Event;

/// Pass on `event`, for the press of shortcut `id`. A full queue drops it (`QUEUED_EVENTS` in `main.rs`).
pub fn pass_on(tx: &async_channel::Sender<Event>, id: &str, event: Event) {
    log::info!("shortcut {id} pressed");
    if let Err(e) = tx.try_send(event) {
        log::warn!("shortcut {id} dropped: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_reaches_the_app() {
        let (tx, rx) = async_channel::bounded(1);
        pass_on(&tx, "price-check", Event::PriceCheck);
        assert_eq!(rx.try_recv(), Ok(Event::PriceCheck));
    }

    #[test]
    fn a_press_beyond_a_full_queue_is_dropped() {
        let (tx, rx) = async_channel::bounded(1);
        pass_on(&tx, "price-check", Event::PriceCheck);
        pass_on(&tx, "toggle-game", Event::ToggleGame);
        assert_eq!((rx.try_recv(), rx.len()), (Ok(Event::PriceCheck), 0), "the first is kept, the second dropped");
    }
}

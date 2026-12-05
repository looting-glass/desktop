//! Counting what the overlay was asked to show (an item, a search, a map view), so a result that
//! arrives for an earlier one is dropped instead of landing on the newer one: a late poe.ninja
//! price on the next item, a slow search's listings after a quicker re-search. Where the result
//! updates the overlay, compare on the Qt thread, where the newer one is set up, so it can't slip
//! in between the check and the update.

use std::sync::atomic::{AtomicU64, Ordering};

pub struct Generation(AtomicU64);

impl Generation {
    pub const fn new() -> Generation {
        Generation(AtomicU64::new(0))
    }

    /// Start a new one; what was started before is no longer current.
    pub fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Whether `generation` is still the latest one started.
    pub fn is_current(&self, generation: u64) -> bool {
        self.0.load(Ordering::SeqCst) == generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_latest_is_current() {
        let checks = Generation::new();
        let first = checks.next();
        assert!(checks.is_current(first));
        let second = checks.next();
        assert!(!checks.is_current(first), "superseded: its results are dropped");
        assert!(checks.is_current(second));
    }
}

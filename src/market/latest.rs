//! Last request wins: the window asks again whenever a field changes, and an answer that
//! arrives after a newer question was asked must not overwrite the newer one's.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct Latest(AtomicU64);

/// Which request an answer belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket(u64);

impl Latest {
    /// A ticket for a new request, which makes every earlier one stale.
    pub fn next(&self) -> Ticket {
        Ticket(self.0.fetch_add(1, Ordering::Relaxed) + 1)
    }

    /// Whether `ticket` is still the newest request's.
    pub fn is_current(&self, ticket: Ticket) -> bool {
        self.0.load(Ordering::Relaxed) == ticket.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_request_is_current() {
        let latest = Latest::default();
        let first = latest.next();
        assert!(latest.is_current(first));
        let second = latest.next();
        assert!(!latest.is_current(first));
        assert!(latest.is_current(second));
    }
}

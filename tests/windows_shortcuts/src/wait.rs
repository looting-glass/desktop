//! Waiting for the desktop and Looting Glass, which answer in their own time.

use std::time::{Duration, Instant};

/// How long anything here may take: a debug build starting on a CI runner is the slowest.
const PATIENCE: Duration = Duration::from_secs(20);

/// Whether `done` came true within `PATIENCE`.
pub fn until(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while !done() {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

/// Let window events already on their way arrive: Windows delivers the one Looting Glass follows
/// (`EVENT_SYSTEM_FOREGROUND`) through its message queue, a moment after the change.
pub fn settle() {
    std::thread::sleep(Duration::from_millis(300));
}

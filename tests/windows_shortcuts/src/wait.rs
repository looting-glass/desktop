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

/// A player's pause between a window coming to the front and the next key press. Looting Glass
/// hears of the change through its message queue (`EVENT_SYSTEM_FOREGROUND`), a moment after it,
/// and has to have its hotkeys registered by the end of this.
pub fn settle() {
    std::thread::sleep(Duration::from_millis(300));
}

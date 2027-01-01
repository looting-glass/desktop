//! Dev aids: environment variables that run Looting Glass on an item file instead of the game,
//! for UI work, screenshots and measuring (see docs/development.md). A dev run price checks a
//! file, never the game, and runs next to the copy in the tray.

/// `LOOTINGGLASS_DEMO=<item.txt>`: price check the file once at start-up.
pub const DEMO: &str = "LOOTINGGLASS_DEMO";
/// `LOOTINGGLASS_SNAPSHOT=<dir>`: save screenshots of the windows there.
pub const SNAPSHOT: &str = "LOOTINGGLASS_SNAPSHOT";
/// `LOOTINGGLASS_MEASURE=<item.txt>`: measure memory and speed on the file (`measure.rs`).
pub const MEASURE: &str = "LOOTINGGLASS_MEASURE";
/// `LOOTINGGLASS_MEASURE_REPEAT=<n>`: price check the file n more times while measuring.
pub const MEASURE_REPEAT: &str = "LOOTINGGLASS_MEASURE_REPEAT";

/// Whether the dev variable `var` is set, to any value.
pub fn is_set(var: &str) -> bool {
    std::env::var_os(var).is_some()
}

/// Whether this is a dev run.
pub fn dev_run() -> bool {
    [DEMO, SNAPSHOT, MEASURE].into_iter().any(is_set)
}

/// Whether this run waits for a check's listings: a snapshot or a measurement.
pub fn waits_for_listings() -> bool {
    [SNAPSHOT, MEASURE].into_iter().any(is_set)
}

/// The item text in the file `var` names, if it's set and readable.
pub fn item_text(var: &str) -> Option<String> {
    let path = std::env::var_os(var)?;
    std::fs::read_to_string(&path).map_err(|e| log::error!("{var}: {e}")).ok()
}

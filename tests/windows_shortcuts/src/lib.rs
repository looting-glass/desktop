//! The price check's shortcut pressed on a real Windows desktop, end to end: from the key press,
//! through the hotkey Looting Glass registers, to the overlay on screen. A stand-in game window
//! takes the game's place (`stand_in_game`), and Looting Glass runs as a program: the debug build
//! from `cargo build` at the top of the repo.
//!
//! The game's hotkeys are registered only while the game or Looting Glass is in front, following
//! the window in front (`src/platform/windows.rs`), so each scenario moves the windows the way a
//! player does before pressing (#230).
//!
//! The scenarios (`tests/scenarios.rs`) press keys on the desktop and replace Looting Glass's
//! config, so they run only on CI's Windows runner (the `windows-shortcuts` job in
//! `.github/workflows/ci.yml`), one at a time:
//!
//! ```text
//! cargo build
//! cargo test --manifest-path tests/windows_shortcuts/Cargo.toml --target-dir target/windows_shortcuts -- --test-threads=1
//! ```

pub mod input;
pub mod looting_glass;
pub mod stand_in_game;
pub mod wait;
pub mod window;

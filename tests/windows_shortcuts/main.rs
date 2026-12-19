//! The price check's shortcut pressed on a real Windows desktop, end to end: from the key press,
//! through the hotkey Looting Glass registers, to the overlay on screen. A stand-in game window
//! takes the game's place (`stand_in_game`).
//!
//! The game's hotkeys are registered only while the game or Looting Glass is in front, following
//! the window in front (`src/platform/windows.rs`), so each scenario moves the windows the way a
//! player does before pressing (#230).
//!
//! The scenarios press keys on the desktop and replace Looting Glass's config, so they run only
//! when asked to, on CI's Windows runner (the `windows-shortcuts` job in `.github/workflows/ci.yml`):
//!
//! ```text
//! cargo test --test windows_shortcuts -- --ignored --test-threads=1
//! ```

#![cfg(windows)]

mod input;
mod looting_glass;
mod stand_in_game;
mod wait;
mod window;

use looting_glass::LootingGlass;
use stand_in_game::Desktop;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_MENU, VK_TAB};

/// The desktop, for one scenario at a time: they share the window in front and the app's config.
fn take_desktop() -> MutexGuard<'static, Desktop> {
    assert!(std::env::var_os("GITHUB_ACTIONS").is_some(), "these scenarios take over the desktop: they run on CI's Windows runner");
    static DESKTOP: LazyLock<Mutex<Desktop>> = LazyLock::new(|| Mutex::new(Desktop::open()));
    // A scenario that failed leaves nothing behind that the next one doesn't reset.
    let desktop = DESKTOP.lock().unwrap_or_else(PoisonError::into_inner);
    desktop.reset();
    desktop
}

/// Press the price check's keys `times` times, the game in front, and see every press reach
/// Looting Glass and the overlay come up.
fn price_check_shows_the_overlay(app: &LootingGlass, desktop: &Desktop, times: usize) {
    app.wait_for_game_hotkeys();
    assert_eq!(app.overlay(), None, "the overlay showed before the press");
    let before = app.price_check_presses();
    for press in 0..times {
        if press > 0 {
            // A player pressing twice in a row.
            std::thread::sleep(Duration::from_millis(150));
        }
        app.press_price_check();
    }
    let report = || format!("{}\n{}", desktop.report(), app.report());
    assert!(wait::until(|| app.price_check_presses() == before + times), "not every press reached Looting Glass. {}", report());
    assert!(wait::until(|| app.overlay().is_some()), "the overlay didn't show. {}", report());
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn the_game_in_front_when_looting_glass_starts() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn the_game_comes_to_the_front_after_looting_glass_starts() {
    let desktop = take_desktop();
    desktop.other.bring_to_front();
    let app = LootingGlass::start();
    desktop.game.bring_to_front();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn alt_tab_away_and_back() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    desktop.other.bring_to_front();
    wait::settle();
    // Alt+Tab goes back to the window that was in front before: the game.
    input::press(&[VK_MENU, VK_TAB]);
    assert!(wait::until(|| window::Window::in_front() == Some(desktop.game)), "Alt+Tab didn't go back to the game. {}", desktop.report());
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn minimize_the_game_and_restore_it() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    desktop.game.minimize();
    wait::settle();
    desktop.game.restore();
    desktop.game.bring_to_front();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn open_settings_and_close_it() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    app.open_settings().close();
    desktop.game.bring_to_front();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
#[ignore = "presses keys on the desktop: CI's windows-shortcuts job runs it"]
fn two_presses_in_a_row() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    price_check_shows_the_overlay(&app, &desktop, 2);
}

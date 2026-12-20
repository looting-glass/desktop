//! The scenarios: each moves the windows as a player does, then presses the price check's keys.

use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use windows_shortcuts::looting_glass::LootingGlass;
use windows_shortcuts::stand_in_game::StandInWindows;
use windows_shortcuts::window::Window;
use windows_shortcuts::{input, wait};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_MENU, VK_TAB};

/// The desktop, for one scenario at a time: they share the window in front and the app's config.
fn take_desktop() -> MutexGuard<'static, StandInWindows> {
    assert!(std::env::var_os("GITHUB_ACTIONS").is_some(), "these scenarios take over the desktop: they run on CI's Windows runner");
    static DESKTOP: LazyLock<Mutex<StandInWindows>> = LazyLock::new(|| Mutex::new(StandInWindows::open()));
    // A scenario that failed leaves nothing behind that the next one doesn't reset.
    let desktop = DESKTOP.lock().unwrap_or_else(PoisonError::into_inner);
    desktop.reset();
    desktop
}

/// Press the price check's keys `times` times, the game in front, and see every press reach
/// Looting Glass, the game copy the item and the overlay come up.
fn price_check_shows_the_overlay(app: &LootingGlass, desktop: &StandInWindows, times: usize) {
    wait::settle();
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
    assert!(wait::until(|| desktop.copies() > 0), "the game wasn't asked to copy the item. {}", report());
    assert!(wait::until(|| app.overlay().is_some()), "the overlay didn't show. {}", report());
}

#[test]
fn the_game_in_front_when_looting_glass_starts() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
fn the_game_comes_to_the_front_after_looting_glass_starts() {
    let desktop = take_desktop();
    desktop.other.bring_to_front();
    let app = LootingGlass::start();
    desktop.game.bring_to_front();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
fn alt_tab_away_and_back() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    desktop.other.bring_to_front();
    wait::settle();
    // Alt+Tab goes back to the window that was in front before: the game.
    input::press(&[VK_MENU, VK_TAB]);
    assert!(wait::until(|| Window::in_front() == Some(desktop.game)), "Alt+Tab didn't go back to the game. {}", desktop.report());
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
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
fn open_settings_and_close_it() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    app.open_settings().close();
    desktop.game.bring_to_front();
    price_check_shows_the_overlay(&app, &desktop, 1);
}

#[test]
fn two_presses_in_a_row() {
    let desktop = take_desktop();
    desktop.game.bring_to_front();
    let app = LootingGlass::start();
    price_check_shows_the_overlay(&app, &desktop, 2);
}

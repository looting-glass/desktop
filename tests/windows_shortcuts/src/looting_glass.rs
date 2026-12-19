//! Looting Glass, run as a player runs it, with its shortcuts (a dev run leaves them alone) but
//! with the mock trade API: nothing reaches GGG.

use crate::window::Window;
use crate::{input, wait};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_D, VK_F9, VK_SHIFT};

/// The debug build of the app, from `cargo build` at the top of the repo.
const APP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/debug/lootingglass.exe");
/// The keys the config gives Settings, which has none by default.
const SETTINGS_KEYS: &str = "Ctrl+Shift+F9";
const SETTINGS_TITLE: &str = "Looting Glass Settings";
/// What the log says of the hotkeys while the game is in front (`register_all`).
const GAME_HOTKEYS_ON: &str = "game in front";

pub struct LootingGlass {
    process: Child,
}

impl LootingGlass {
    /// Start Looting Glass on a fresh log and the config the scenarios need, and wait for its
    /// hotkeys.
    pub fn start() -> LootingGlass {
        let dir = config_dir();
        std::fs::create_dir_all(&dir).expect("can't make the config folder");
        std::fs::write(dir.join("config.toml"), format!("[shortcuts]\nsettings = \"{SETTINGS_KEYS}\"\n")).expect("can't write the config");
        // Otherwise the last scenario's log reads as this one's until the app starts a new one.
        match std::fs::remove_file(log_path()) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => panic!("can't remove the last log: {e}"),
            _ => {}
        }
        let process = Command::new(APP)
            .env("LOOTINGGLASS_MOCK", "1")
            // The log file says the same, and a failed scenario shows it.
            .stderr(Stdio::null())
            .spawn()
            .expect("can't start Looting Glass: build it first");
        let app = LootingGlass { process };
        assert!(wait::until(|| app.log().contains("hotkeys registered")), "Looting Glass didn't register its hotkeys.\n{}", app.report());
        app
    }

    /// Wait until the game's hotkeys are registered, as they should be with the game in front.
    pub fn wait_for_game_hotkeys(&self) {
        wait::settle();
        let on = || self.log().lines().rfind(|l| l.contains("hotkeys registered")).is_some_and(|l| l.ends_with(GAME_HOTKEYS_ON));
        assert!(wait::until(on), "the game is in front, but Looting Glass didn't register its hotkeys.\n{}", self.report());
    }

    /// Press the price check's keys (the default, Ctrl+D).
    pub fn press_price_check(&self) {
        input::press(&[VK_CONTROL, VK_D]);
    }

    /// How many presses of the price check reached Looting Glass.
    pub fn price_check_presses(&self) -> usize {
        self.log().matches("shortcut price-check pressed").count()
    }

    /// Open Settings with its keys, and return its window.
    pub fn open_settings(&self) -> Window {
        input::press(&[VK_CONTROL, VK_SHIFT, VK_F9]);
        let settings = || self.windows().into_iter().find(|w| w.title() == SETTINGS_TITLE);
        assert!(wait::until(|| settings().is_some()), "Settings didn't open.\n{}", self.report());
        settings().expect("Settings stays open")
    }

    /// The overlay, while it shows: Looting Glass's window that isn't Settings.
    pub fn overlay(&self) -> Option<Window> {
        self.windows().into_iter().find(|w| w.title() != SETTINGS_TITLE)
    }

    fn windows(&self) -> Vec<Window> {
        Window::shown_by(self.process.id())
    }

    /// Looting Glass's side of a scenario that failed: its windows and its log.
    pub fn report(&self) -> String {
        format!("Looting Glass's windows: {:?}\nIts log:\n{}", self.windows(), self.log())
    }

    fn log(&self) -> String {
        std::fs::read_to_string(log_path()).unwrap_or_default()
    }
}

impl Drop for LootingGlass {
    fn drop(&mut self) {
        // Ending it frees its hotkeys and its lock for the next scenario's copy.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Where Looting Glass keeps its config and log (`Config::dir`).
fn config_dir() -> PathBuf {
    dirs::config_dir().expect("Windows has a config folder").join("lootingglass")
}

fn log_path() -> PathBuf {
    config_dir().join("lootingglass.log")
}

//! Platform layer: everything that talks to the desktop. The rest of the app (item parsing,
//! trade/poe.ninja clients, Qt UI) is platform-independent and only calls the `Platform` trait.
//!
//! Every backend implements `Platform`, so the compiler checks each against the same contract,
//! and `Desktop` names this build's.
//!
//! The overlay window itself is set up in `cpp/overlay.cpp` (layer-shell on Wayland, a tool
//! window elsewhere); the Windows tray icon (QSystemTrayIcon) in `cpp/main.cpp`.

use crate::Event;
use crate::config::Game;
use crate::game_paste::Paste;
use anyhow::Result;
use std::future::Future;

/// What the app needs from the desktop.
pub trait Platform {
    /// One-time setup at start: app registration, warm-ups.
    async fn init();
    /// Register the global shortcuts and send their events to `tx` for as long as the app runs.
    async fn run_shortcuts(tx: async_channel::Sender<Event>) -> Result<()>;
    /// How the app works with this desktop, for the settings window.
    async fn desktop_info() -> DesktopInfo;
    /// The shortcuts and their keys, for the settings window.
    async fn shortcut_list() -> ShortcutList;
    /// How a recorded key combination (`key`, Qt's) reads and who else uses it, before it's
    /// saved for shortcut `id`.
    async fn check_shortcut(id: &str, key: i32) -> ShortcutCheck;
    /// Bind each shortcut id in `keys` to its Qt key combination (0 = none), where the settings
    /// window can (KDE, Hyprland, Windows); elsewhere an error.
    async fn set_shortcuts(keys: &[(String, i32)]) -> Result<()>;
    /// Keep the shortcuts' binds in a file at `path`, which the desktop's config sources
    /// (Hyprland); elsewhere an error.
    async fn use_shortcut_file(path: &str) -> Result<()>;
    /// Pause the global shortcuts while the settings window records keys (`on`), or resume them.
    /// Called through `shortcut_pause`, which keeps the calls in order and lifts the pause on quit.
    async fn block_shortcuts(on: bool);
    /// Open the desktop's own shortcut editor, where it has one.
    async fn configure_shortcuts();
    /// The config changed (the player's chat commands may have): register the shortcuts anew.
    async fn reload_shortcuts();
    /// `lootingglass trigger <id>`: hand shortcut `id` to the running instance. Blocking.
    fn trigger(id: &str) -> Result<()>;
    /// Show a desktop notification, which runs `on_click` when clicked. False when none could be
    /// shown, for the caller to say it some other way.
    async fn notify(summary: &str, body: &str, on_click: Option<Event>) -> bool;
    /// Make the game copy the hovered item; return its text and the game's window.
    async fn copy_item() -> Result<Copied>;
    /// Focus the game and paste it what `paste_for` gives for its window (`game_paste`), then put
    /// the player's own clipboard text back. Nothing is sent unless the game's window was found
    /// and focused: the keys would go to whatever has the focus, sending a message or replacing
    /// text there.
    async fn paste_into_game<F>(paste_for: impl FnOnce(GameWindow) -> F) -> Result<()>
    where
        F: Future<Output = Result<Paste>>;
    /// Give the keyboard back to the game (after the overlay closes, before copying).
    async fn focus_game();
    /// Show the tray icon, with `game` ticked in its menu.
    async fn spawn_tray(game: Game);
    /// Tick `game` in the tray menu.
    async fn set_tray_game(game: Game);
    /// The newer version the tray menu offers to update to ("Update to …"), or none.
    async fn set_tray_update(version: Option<String>);
}

/// What a copy from the game brought back.
#[derive(Debug, Clone)]
pub struct Copied {
    /// The item's text.
    pub text: String,
    /// The game's window, where the desktop says which it is.
    pub window: Option<GameWindow>,
}

/// The game window as the desktop describes it, which tells the two games apart (`detect`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameWindow {
    /// Window class (X11, Windows) or app id (Wayland).
    pub class: String,
    pub title: String,
}

/// How the app does each job on this desktop, for the settings window.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DesktopInfo {
    /// "Desktop: Umbriel · Shortcuts: command · Copy: virtual keyboard · …"
    pub summary: String,
    /// What this desktop can't do, in words for the user.
    pub missing: Vec<String>,
}

impl DesktopInfo {
    /// `providers` are (role, provider) pairs, such as ("Copy", "virtual keyboard").
    fn new(desktop: &str, providers: &[(&str, &str)], missing: Vec<String>) -> DesktopInfo {
        let desktop = if desktop.is_empty() { "unknown" } else { desktop };
        let summary = std::iter::once(format!("Desktop: {desktop}"))
            .chain(providers.iter().map(|(role, provider)| format!("{role}: {provider}")))
            .collect::<Vec<_>>()
            .join(" · ");
        DesktopInfo { summary, missing }
    }
}

/// Global shortcuts as the settings window shows them.
#[derive(Debug, Clone, Default)]
pub struct ShortcutList {
    /// The keys can be changed in the settings window itself.
    pub editable_here: bool,
    /// How to bind the keys, from the shortcuts provider in use.
    pub bind_help: BindHelp,
    pub rows: Vec<crate::shortcut_list::ShortcutRow>,
    pub error: String,
    /// Hyprland: the file of binds Looting Glass writes, which the user's config sources.
    pub file: Option<ShortcutFile>,
    /// The game shortcuts (`Scope::Game`) take their keys only while the game is in front (KDE,
    /// Windows); elsewhere every shortcut is global.
    pub game_only: bool,
}

/// The file Looting Glass binds its shortcuts in (Hyprland), as Settings shows it.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ShortcutFile {
    /// Where it is ("~/.config/hypr/lootingglass.lua"). Until it's set up, where it would go,
    /// for the user to confirm or change.
    pub path: String,
    pub set_up: bool,
    /// The line for the user's own config, while Hyprland hasn't loaded the file; else empty.
    pub source_line: String,
    /// Shortcuts the user's config binds outside the file, in words; empty for none.
    pub bound_elsewhere: String,
}

/// How to bind our shortcuts on this desktop, in its own terms.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct BindHelp {
    /// What to do, in a sentence or two.
    pub text: String,
    /// Lines to add to the window manager's config, one per shortcut; empty when the keys are
    /// set somewhere else.
    pub snippet: String,
    /// The desktop has its own shortcut editor, which `configure_shortcuts` opens.
    pub desktop_editor: bool,
}

/// A key combination recorded in the settings window, before it's saved.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ShortcutCheck {
    pub id: String,
    pub key: i32,
    /// "Ctrl+D", or empty for none.
    pub keys: String,
    /// "org.chromium.Chromium: Electron shortcut Ctrl+D" when another shortcut uses the key.
    pub conflict: String,
    /// Why the key can't be used here, in words; empty when it can.
    pub refused: String,
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Linux as Desktop;

mod game_clipboard;
#[cfg(any(windows, test))]
mod hotkey;
#[cfg(any(windows, test))]
mod own_hotkeys;
mod qt_keys;
mod shortcut_press;
pub use game_clipboard::clipboard_turn;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::Windows as Desktop;

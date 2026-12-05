//! Platform layer: everything that talks to the desktop. The rest of the app (item parsing,
//! trade/poe.ninja clients, Qt UI) is platform-independent and only calls the functions below.
//!
//! Every backend must provide:
//! - `async fn init()`                         — one-time setup (app registration, warm-ups)
//! - `async fn run_shortcuts(Sender<Event>)`   — register global hotkeys, forward activations
//! - `async fn desktop_info() -> DesktopInfo`  — how the app works with this desktop, for the settings window
//! - `async fn shortcut_list() -> ShortcutList` — current bindings, for the settings window
//! - `async fn check_shortcut(&str, i32)`      — a recorded key's text and who else uses it
//! - `async fn set_shortcuts(&[(String, i32)])` — bind Qt key combinations (KDE, Hyprland; elsewhere an error)
//! - `async fn use_shortcut_file(&str)`        — keep the binds in a file the desktop's config sources (Hyprland)
//! - `async fn block_shortcuts(bool)`          — pause global shortcuts while recording keys
//! - `async fn configure_shortcuts()`          — open the desktop's hotkey editor
//! - `async fn reload_shortcuts()`             — config changed; register the shortcuts anew
//! - `fn trigger(&str) -> Result<()>`          — `lootingglass trigger <id>`: hand a shortcut to the running instance
//! - `async fn notify(&str, &str, Option<Event>) -> bool` — desktop notification (false: none shown)
//! - `async fn copy_item() -> Result<Copied>`  — make the game copy the hovered item, return its text and window
//! - `async fn paste_into_game(paste_for) -> Result<()>` — focus the game, paste what's given for its window
//! - `async fn focus_game()`                   — give keyboard focus back to the game
//! - `async fn spawn_tray(Game)` / `async fn set_tray_game(Game)` — system tray icon
//! - `async fn set_tray_update(Option<String>)` — newer version for the tray menu ("Update to …")
//!
//! The overlay window itself is set up in `cpp/main.cpp` (layer-shell on Linux), as is the
//! Windows tray icon (QSystemTrayIcon).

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
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ShortcutList {
    /// The keys can be changed in the settings window itself.
    pub editable_here: bool,
    /// How to bind the keys, from the shortcuts provider in use.
    pub bind_help: BindHelp,
    pub rows: Vec<ShortcutRow>,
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

#[derive(Debug, Clone, serde::Serialize)]
pub struct ShortcutRow {
    pub id: String,
    pub description: String,
    /// The part of *Settings → Shortcuts* it's listed in.
    pub section: crate::shortcut_list::Section,
    /// A built-in chat command's line ("/hideout"), or empty.
    pub line: String,
    /// "PoE 1" for a chat command only that game has, or empty.
    pub only_in: String,
    /// One of the player's own chat commands, which Settings lists from the config to edit.
    pub own: bool,
    /// It acts on the game (`Scope::Game`).
    pub in_game: bool,
    /// "Ctrl+D", or empty when unassigned.
    pub keys: String,
}

impl ShortcutRow {
    fn new(shortcut: crate::shortcut_list::Shortcut, keys: String) -> ShortcutRow {
        use crate::shortcut_list::Kind;
        let (line, only_in) = match shortcut.kind {
            Kind::Chat { line, only_in } => (line, only_in.map(|game| game.short()).unwrap_or_default()),
            Kind::App | Kind::OwnChat => ("", ""),
        };
        ShortcutRow {
            own: shortcut.kind == Kind::OwnChat,
            in_game: shortcut.scope == crate::shortcut_list::Scope::Game,
            line: line.into(),
            only_in: only_in.into(),
            id: shortcut.id,
            description: shortcut.description,
            section: shortcut.section,
            keys,
        }
    }
}

/// A row for each shortcut in settings order, the player's chat commands (`own`) included, with
/// the keys `keys_of` gives it.
fn shortcut_rows(own: &[crate::config::OwnCommand], keys_of: impl Fn(&crate::shortcut_list::Shortcut) -> String) -> Vec<ShortcutRow> {
    crate::shortcut_list::all(own)
        .into_iter()
        .map(|shortcut| {
            let keys = keys_of(&shortcut);
            ShortcutRow::new(shortcut, keys)
        })
        .collect()
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(any(windows, test))]
mod hotkey;
mod paste;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

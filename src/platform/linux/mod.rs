//! Linux (Wayland). Each job the app needs from the desktop is a role with interchangeable
//! providers (`shortcuts`, `keys`, `focus`, `clipboard`). Which provider a session gets is
//! decided once, from what the desktop offers (`facts`), by the pure `select::select`; the
//! functions below delegate to that selection.

mod cli;
mod clipboard;
#[cfg(test)]
mod desktops;
mod facts;
#[cfg(test)]
mod fixtures;
mod focus;
mod hyprland;
mod keys;
mod kwin;
mod notify;
mod overlay;
mod select;
mod shortcuts;
mod tray;

use super::{Copied, DesktopInfo, GameWindow, ShortcutCheck, ShortcutList};
use crate::game_paste::Paste;
use crate::Event;
use anyhow::Result;
use facts::Facts;
use regex::Regex;
use select::Selection;
use std::future::Future;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::sync::OnceCell;

pub use notify::show as notify;
pub use tray::{set_game as set_tray_game, set_update as set_tray_update, spawn as spawn_tray};

/// Our app id, as the portals, kglobalaccel and the notification server know us.
const APP_ID: &str = "dev.lootingglass.LootingGlass";

/// The game window's title as a regex: PoE 1 or PoE 2, but not e.g. a "Trade - Path of Exile"
/// browser tab, thanks to the anchors.
const GAME_TITLE: &str = "^Path of Exile( 2)?$";

/// Whether a window with this title is the game (`GAME_TITLE`).
fn is_game_title(title: &str) -> bool {
    static GAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(GAME_TITLE).unwrap());
    GAME.is_match(title)
}

/// The desktop this session runs on and the providers chosen for it.
struct Desktop {
    /// `Facts::desktop`, for the settings window.
    name: String,
    selection: Selection,
}

/// Probed and chosen on first use.
async fn desktop() -> &'static Desktop {
    static DESKTOP: OnceCell<Desktop> = OnceCell::const_new();
    DESKTOP
        .get_or_init(|| async {
            let facts = Facts::probe().await;
            log::debug!("{facts:?}");
            let selection = select::select(&facts);
            log::info!("desktop {:?}: {selection:?}", facts.desktop);
            Desktop { name: facts.desktop, selection }
        })
        .await
}

async fn selection() -> &'static Selection {
    &desktop().await.selection
}

pub async fn init() {
    register_app().await;
    // A dev run never copies from the game, and warming up would ask for the remote desktop
    // portal's permission on every run.
    if let Ok(keys) = selection().await.keys
        && !crate::dev::dev_run()
    {
        keys.warm_up();
    }
}

/// Tell the portals which .desktop file we are (needed for unsandboxed apps).
async fn register_app() {
    match APP_ID.try_into() {
        Ok(id) => {
            if let Err(e) = ashpd::register_host_app(id).await {
                log::warn!("portal host registration failed (old xdg-desktop-portal?): {e}");
            }
        }
        Err(e) => log::warn!("bad app id: {e}"),
    }
}

/// Give keyboard focus back to the game (after the overlay closes, before copying).
pub async fn focus_game() {
    selection().await.focus.focus_game().await;
}

/// Make the game copy the hovered item; return the clipboard text and the game's window.
pub async fn copy_item() -> Result<Copied> {
    let selection = selection().await;
    let clipboard = selection.clipboard?;
    let keys = selection.keys?;
    // Clear first so a missed keystroke can't silently return the previous item.
    tokio::task::spawn_blocking(move || clipboard.clear()).await?;
    // The overlay may have held keyboard focus; make sure Ctrl+C reaches the game.
    let window = selection.focus.focus_game().await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    keys.send_copy().await?;
    // Wine/XWayland can take a while to publish the selection; poll for up to 1.5s.
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Some(now) = tokio::task::spawn_blocking(move || clipboard.read()).await?
            && !now.trim().is_empty()
        {
            return Ok(Copied { text: now, window });
        }
    }
    anyhow::bail!("Nothing was copied. Hover over an item in the game and press the shortcut again.")
}

/// Focus the game and paste it what `paste_for` gives for its window (`game_paste`), then put the
/// player's own clipboard text back. Nothing is sent unless the game's window was found and
/// focused: the keys would go to whatever has the focus, sending a message or replacing text there.
pub async fn paste_into_game<F>(paste_for: impl FnOnce(GameWindow) -> F) -> Result<()>
where
    F: Future<Output = Result<Paste>>,
{
    let selection = selection().await;
    let (keys, clipboard) = (selection.keys?, selection.clipboard?);
    if selection.focus == focus::Focus::None {
        anyhow::bail!("This desktop doesn't let Looting Glass make sure the game has the focus, so it sends nothing to the game.");
    }
    let Some(window) = selection.focus.focus_game().await else {
        anyhow::bail!("The game window wasn't found, so nothing was sent to it.");
    };
    let Paste { text, steps } = paste_for(window).await?;
    // Working out the paste may have waited on the network (the first stash search of a session
    // loads the game's mod texts), and the player may have switched windows meanwhile.
    if selection.focus.focus_game().await.is_none() {
        anyhow::bail!("The game window is gone, so nothing was sent to it.");
    }
    super::paste::with_text_on_clipboard(clipboard, text, keys.send_steps(steps)).await
}

pub async fn run_shortcuts(tx: async_channel::Sender<Event>) -> Result<()> {
    selection().await.shortcuts.run(tx).await
}

/// Hand shortcut `id` to the running instance (`lootingglass trigger <id>`). Blocking.
pub fn trigger(id: &str) -> Result<()> {
    shortcuts::trigger(id)
}

/// The config changed: the player's chat commands may have, so register the shortcuts anew.
pub async fn reload_shortcuts() {
    selection().await.shortcuts.reload().await
}

/// How the app does each job on this desktop, for the settings window.
pub async fn desktop_info() -> DesktopInfo {
    let desktop = desktop().await;
    desktop.selection.describe(&desktop.name)
}

/// Our global shortcuts for the settings window.
pub async fn shortcut_list() -> ShortcutList {
    selection().await.shortcuts.list().await
}

/// Bind each shortcut id in `keys` to its key, a Qt key combination (0 = none) (KDE, Hyprland).
pub async fn set_shortcuts(keys: &[(String, i32)]) -> Result<()> {
    selection().await.shortcuts.set(keys).await
}

/// Keep the shortcuts' binds in a file at `path`, which the desktop's config sources (Hyprland).
pub async fn use_shortcut_file(path: &str) -> Result<()> {
    selection().await.shortcuts.use_file(path).await
}

/// How `key` reads ("Ctrl+D") and who else uses it, before it's saved (KDE, Hyprland).
pub async fn check_shortcut(id: &str, key: i32) -> ShortcutCheck {
    selection().await.shortcuts.check(id, key).await
}

/// Pause global shortcuts while a new key combination is being recorded (KDE only).
pub async fn block_shortcuts(on: bool) {
    selection().await.shortcuts.block(on).await
}

/// Open the desktop's shortcut editor.
pub async fn configure_shortcuts() {
    selection().await.shortcuts.configure().await
}

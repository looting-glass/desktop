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

use super::{Copied, DesktopInfo, GameWindow, Platform, ShortcutCheck, ShortcutList};
use crate::config::Game;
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

/// This build's desktop (`Platform`), on Linux.
pub struct Linux;

impl Platform for Linux {
    async fn init() {
        register_app().await;
        // A dev run never copies from the game, and warming up would ask for the remote desktop
        // portal's permission on every run.
        if let Ok(keys) = selection().await.keys
            && !crate::dev::dev_run()
        {
            keys.warm_up();
        }
    }

    async fn focus_game() {
        selection().await.focus.focus_game().await;
    }

    async fn copy_item() -> Result<Copied> {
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

    async fn paste_into_game<F>(paste_for: impl FnOnce(GameWindow) -> F) -> Result<()>
    where
        F: Future<Output = Result<Paste>>,
    {
        let selection = selection().await;
        let (keys, clipboard) = (selection.keys?, selection.clipboard?);
        if selection.focus == focus::Focus::None {
            anyhow::bail!("This desktop doesn't let Looting Glass make sure the game has the focus, so it sends nothing to the game.");
        }
        let focus = selection.focus;
        super::paste::focused_paste(move || focus.focus_game(), paste_for, |Paste { text, steps }| {
            super::paste::with_text_on_clipboard(clipboard, text, keys.send_steps(steps))
        })
        .await
    }

    async fn run_shortcuts(tx: async_channel::Sender<Event>) -> Result<()> {
        selection().await.shortcuts.run(tx).await
    }

    fn trigger(id: &str) -> Result<()> {
        shortcuts::trigger(id)
    }

    async fn reload_shortcuts() {
        selection().await.shortcuts.reload().await
    }

    async fn desktop_info() -> DesktopInfo {
        let desktop = desktop().await;
        desktop.selection.describe(&desktop.name)
    }

    async fn shortcut_list() -> ShortcutList {
        selection().await.shortcuts.list().await
    }

    async fn set_shortcuts(keys: &[(String, i32)]) -> Result<()> {
        selection().await.shortcuts.set(keys).await
    }

    async fn use_shortcut_file(path: &str) -> Result<()> {
        selection().await.shortcuts.use_file(path).await
    }

    async fn check_shortcut(id: &str, key: i32) -> ShortcutCheck {
        selection().await.shortcuts.check(id, key).await
    }

    async fn block_shortcuts(on: bool) {
        selection().await.shortcuts.block(on).await
    }

    async fn configure_shortcuts() {
        selection().await.shortcuts.configure().await
    }

    async fn notify(summary: &str, body: &str, on_click: Option<Event>) -> bool {
        notify::show(summary, body, on_click).await
    }

    async fn spawn_tray(game: Game) {
        tray::spawn(game).await
    }

    async fn set_tray_game(game: Game) {
        tray::set_game(game).await
    }

    async fn set_tray_update(version: Option<String>) {
        tray::set_update(version).await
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

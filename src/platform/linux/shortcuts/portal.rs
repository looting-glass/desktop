//! The GlobalShortcuts portal: hotkeys that work while the game has focus, bound in the
//! desktop's own shortcut settings.

use crate::Event;
use crate::shortcut_list::Shortcut;
use crate::platform::BindHelp;
use anyhow::{Context, Result};
use ashpd::desktop::{
    Session,
    global_shortcuts::{GlobalShortcuts, NewShortcut},
};
use futures_util::StreamExt;
use tokio::sync::{Mutex, OnceCell};

struct Shortcuts {
    gs: GlobalShortcuts,
    /// Replaced when the shortcuts change (`rebind`).
    bound: Mutex<Bound>,
}

/// The session our shortcuts are bound in, and their ids and descriptions as bound.
struct Bound {
    session: Session<GlobalShortcuts>,
    names: Vec<(String, String)>,
}
static SHORTCUTS: OnceCell<Shortcuts> = OnceCell::const_new();

/// A new session with `shortcuts` bound in it.
async fn bound_session(gs: &GlobalShortcuts, shortcuts: &[Shortcut]) -> Result<Session<GlobalShortcuts>> {
    let session = gs.create_session(Default::default()).await?;
    let new: Vec<NewShortcut> =
        shortcuts.iter().map(|s| NewShortcut::new(&s.id, &s.description).preferred_trigger(s.default_keys)).collect();
    gs.bind_shortcuts(&session, &new, None, Default::default()).await?.response()?;
    Ok(session)
}

/// What the desktop shows of the shortcuts: an own chat command's description is its line, so
/// editing the line changes it.
fn names(shortcuts: &[Shortcut]) -> Vec<(String, String)> {
    shortcuts.iter().map(|s| (s.id.clone(), s.description.clone())).collect()
}

pub async fn run(tx: async_channel::Sender<Event>) -> Result<()> {
    let sc = SHORTCUTS
        .get_or_try_init(|| async {
            let gs = GlobalShortcuts::new().await?;
            let shortcuts = super::shortcuts();
            let session = bound_session(&gs, &shortcuts).await?;
            anyhow::Ok(Shortcuts { gs, bound: Mutex::new(Bound { session, names: names(&shortcuts) }) })
        })
        .await
        .context("GlobalShortcuts portal unavailable")?;

    // The portal's signal, whichever session the shortcut is bound in.
    let mut stream = sc.gs.receive_activated().await?;
    while let Some(a) = stream.next().await {
        let Some(ev) = super::event(a.shortcut_id()) else { continue };
        if let Err(e) = tx.try_send(ev) {
            log::warn!("shortcut {} dropped: {e}", a.shortcut_id());
        }
    }
    Ok(())
}

/// Bind the shortcuts again when the player's chat commands changed (added, deleted or edited): a
/// session's shortcuts are bound once, so they go into a new one. Returns the ids no longer bound.
///
/// The old session is closed first: closing it after the new one is bound could switch off the
/// ids both have (KDE's portal marks a closed session's shortcuts inactive), which would leave
/// even the price check without its keys. The keys themselves stay in the desktop's settings.
pub async fn rebind() -> Vec<String> {
    let Some(sc) = SHORTCUTS.get() else { return Vec::new() };
    let shortcuts = super::shortcuts();
    let mut bound = sc.bound.lock().await;
    let new_names = names(&shortcuts);
    if bound.names == new_names {
        return Vec::new();
    }
    if let Err(e) = bound.session.close().await {
        log::warn!("closing the previous shortcuts session: {e:#}");
    }
    let session = match bound_session(&sc.gs, &shortcuts).await {
        Ok(session) => session,
        Err(e) => {
            log::error!("binding the changed shortcuts, they work again after a restart: {e:#}");
            return Vec::new();
        }
    };
    let old = std::mem::replace(&mut *bound, Bound { session, names: new_names });
    old.names.into_iter().map(|(id, _)| id).filter(|id| !bound.names.iter().any(|(kept, _)| kept == id)).collect()
}

/// Current triggers as the portal describes them ("Ctrl+D"), by shortcut id.
pub async fn triggers() -> Result<std::collections::HashMap<String, String>> {
    let sc = SHORTCUTS.get().context("Global shortcuts portal not connected")?;
    let list = sc.gs.list_shortcuts(&sc.bound.lock().await.session, Default::default()).await?.response()?;
    Ok(list.shortcuts().iter().map(|s| (s.id().to_string(), s.trigger_description().to_string())).collect())
}

/// Open the portal's shortcut editor; false when it has none (Hyprland binds them in its
/// config, older portals lack ConfigureShortcuts).
pub async fn configure() -> bool {
    match SHORTCUTS.get() {
        Some(sc) => sc.gs.configure_shortcuts(&sc.bound.lock().await.session, None, Default::default()).await.is_ok(),
        None => false,
    }
}

/// The keys are set in the desktop's own shortcut editor.
pub fn bind_help() -> BindHelp {
    BindHelp { text: "Your desktop manages these shortcuts.".into(), snippet: String::new(), desktop_editor: true }
}

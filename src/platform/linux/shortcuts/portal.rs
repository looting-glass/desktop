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
    /// The session our shortcuts are bound in, and their ids; replaced when they change
    /// (`rebind`).
    bound: Mutex<(Session<GlobalShortcuts>, Vec<String>)>,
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

fn ids(shortcuts: &[Shortcut]) -> Vec<String> {
    shortcuts.iter().map(|s| s.id.clone()).collect()
}

pub async fn run(tx: async_channel::Sender<Event>) -> Result<()> {
    let sc = SHORTCUTS
        .get_or_try_init(|| async {
            let gs = GlobalShortcuts::new().await?;
            let shortcuts = super::shortcuts();
            let session = bound_session(&gs, &shortcuts).await?;
            anyhow::Ok(Shortcuts { gs, bound: Mutex::new((session, ids(&shortcuts))) })
        })
        .await
        .context("GlobalShortcuts portal unavailable")?;

    // The portal's signal, whichever session the shortcut is bound in.
    let mut stream = sc.gs.receive_activated().await?;
    while let Some(a) = stream.next().await {
        let Some(ev) = super::event(a.shortcut_id()) else { continue };
        let _ = tx.send(ev).await;
    }
    Ok(())
}

/// Bind the shortcuts again when the player's chat commands changed which there are: a
/// session's shortcuts are bound once, so they go into a new one. Returns the ids no longer bound.
pub async fn rebind() -> Vec<String> {
    let Some(sc) = SHORTCUTS.get() else { return Vec::new() };
    let shortcuts = super::shortcuts();
    let mut bound = sc.bound.lock().await;
    if bound.1 == ids(&shortcuts) {
        return Vec::new();
    }
    match bound_session(&sc.gs, &shortcuts).await {
        Ok(session) => {
            let (old, old_ids) = std::mem::replace(&mut *bound, (session, ids(&shortcuts)));
            if let Err(e) = old.close().await {
                log::warn!("closing the previous shortcuts session: {e:#}");
            }
            old_ids.into_iter().filter(|id| !bound.1.contains(id)).collect()
        }
        Err(e) => {
            log::warn!("binding the changed shortcuts: {e:#}");
            Vec::new()
        }
    }
}

/// Current triggers as the portal describes them ("Ctrl+D"), by shortcut id.
pub async fn triggers() -> Result<std::collections::HashMap<String, String>> {
    let sc = SHORTCUTS.get().context("Global shortcuts portal not connected")?;
    let list = sc.gs.list_shortcuts(&sc.bound.lock().await.0, Default::default()).await?.response()?;
    Ok(list.shortcuts().iter().map(|s| (s.id().to_string(), s.trigger_description().to_string())).collect())
}

/// Open the portal's shortcut editor; false when it has none (Hyprland binds them in its
/// config, older portals lack ConfigureShortcuts).
pub async fn configure() -> bool {
    match SHORTCUTS.get() {
        Some(sc) => sc.gs.configure_shortcuts(&sc.bound.lock().await.0, None, Default::default()).await.is_ok(),
        None => false,
    }
}

/// The keys are set in the desktop's own shortcut editor.
pub fn bind_help() -> BindHelp {
    BindHelp { text: "Your desktop manages these shortcuts.".into(), snippet: String::new(), desktop_editor: true }
}

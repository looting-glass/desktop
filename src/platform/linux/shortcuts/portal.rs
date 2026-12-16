//! The GlobalShortcuts portal: hotkeys that work while the game has focus, bound in the
//! desktop's own shortcut settings.

use crate::Event;
use crate::platform::{BindHelp, shortcut_press};
use crate::shortcut_list::{Scope, Shortcut};
use anyhow::{Context, Result};
use ashpd::desktop::{
    Session,
    global_shortcuts::{GlobalShortcuts, NewShortcut},
};
use futures_util::StreamExt;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, OnceCell};

struct Shortcuts {
    gs: GlobalShortcuts,
    /// Changed when the shortcuts change (`rebind`) or the game comes and goes (`set_game_in_front`).
    bound: Mutex<Bound>,
}

/// How our shortcuts are spread over sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// All in one session, bound all along.
    One,
    /// KDE: those that work anywhere in a session bound all along, and the game's (`Scope::Game`)
    /// in one bound only while the game is in front. Closing a session switches its shortcuts off
    /// with their keys kept, so the keys reach the window in front (F5 reloads a web page again);
    /// binding a new one switches them back on.
    ByScope,
}

/// The sessions our shortcuts are bound in.
struct Bound {
    layout: Layout,
    anywhere: Part,
    /// The game's shortcuts, with `Layout::ByScope` while the game is in front; else None.
    game: Option<Part>,
    game_in_front: bool,
    /// Every shortcut id as last bound, to tell which a change removed.
    ids: Vec<String>,
}

/// A session, and the ids and descriptions bound in it.
struct Part {
    session: Session<GlobalShortcuts>,
    names: Vec<(String, String)>,
}

/// Deliveries of the same shortcut closer together than this are one press: no one presses a key
/// twice within 30 ms, while KDE's copies of one press arrive within the same microsecond.
const ONE_PRESS: Duration = Duration::from_millis(30);

/// Tells a key press from the same press delivered again. Once the game's session has been closed
/// and bound again, KDE delivers a press of a game shortcut more than once, under the live
/// session's name and with no timestamp (always 0), and a press must do one thing: one chat line,
/// as GGG's rules ask.
#[derive(Default)]
struct Presses {
    last: Option<(String, Instant)>,
}

impl Presses {
    /// Whether this delivery of shortcut `id`, arriving at `now`, is a new press.
    fn is_new(&mut self, id: &str, now: Instant) -> bool {
        let again = self.last.as_ref().is_some_and(|(last, at)| last == id && now.duration_since(*at) < ONE_PRESS);
        if !again {
            self.last = Some((id.to_string(), now));
        }
        !again
    }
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

async fn bind_part(gs: &GlobalShortcuts, shortcuts: &[Shortcut]) -> Result<Part> {
    Ok(Part { session: bound_session(gs, shortcuts).await?, names: names(shortcuts) })
}

/// Close `part`'s session, switching its shortcuts off.
async fn close(part: Part) {
    if let Err(e) = part.session.close().await {
        log::warn!("closing a shortcuts session: {e:#}");
    }
}

/// What the desktop shows of the shortcuts: an own chat command's description is its line, so
/// editing the line changes it.
fn names(shortcuts: &[Shortcut]) -> Vec<(String, String)> {
    shortcuts.iter().map(|s| (s.id.clone(), s.description.clone())).collect()
}

/// `shortcuts` as `layout` spreads them: those bound all along, and those bound while the game is
/// in front.
fn parts(layout: Layout, shortcuts: Vec<Shortcut>) -> (Vec<Shortcut>, Vec<Shortcut>) {
    match layout {
        Layout::One => (shortcuts, Vec::new()),
        Layout::ByScope => shortcuts.into_iter().partition(|s| s.scope == Scope::Anywhere),
    }
}

/// The portal with our shortcuts bound, binding them in `layout` on first use. Until told
/// otherwise (`set_game_in_front`), the game is taken to be in front, so every shortcut works.
async fn bound(layout: Layout) -> Result<&'static Shortcuts> {
    SHORTCUTS
        .get_or_try_init(|| async {
            let gs = GlobalShortcuts::new().await?;
            let all = super::shortcuts();
            let ids = all.iter().map(|s| s.id.clone()).collect();
            let (anywhere, _) = parts(layout, all);
            let anywhere = bind_part(&gs, &anywhere).await?;
            let mut bound = Bound { layout, anywhere, game: None, game_in_front: true, ids };
            reconcile_game(&gs, &mut bound).await;
            anyhow::Ok(Shortcuts { gs, bound: Mutex::new(bound) })
        })
        .await
        .context("GlobalShortcuts portal unavailable")
}

/// Bind our shortcuts now in `layout`, if they aren't yet.
pub async fn bind(layout: Layout) -> Result<()> {
    bound(layout).await.map(|_| ())
}

pub async fn run(tx: async_channel::Sender<Event>) -> Result<()> {
    // KDE has bound them already, by scope (`bind`).
    let sc = bound(Layout::One).await?;

    // The portal's signal, whichever session the shortcut is bound in.
    let mut stream = sc.gs.receive_activated().await?;
    let mut presses = Presses::default();
    while let Some(a) = stream.next().await {
        if !presses.is_new(a.shortcut_id(), Instant::now()) {
            log::debug!("shortcut {} delivered again for the same press; ignored", a.shortcut_id());
            continue;
        }
        let Some(ev) = super::event(a.shortcut_id()) else {
            log::warn!("shortcut {} pressed, but it's no longer one of ours", a.shortcut_id());
            continue;
        };
        shortcut_press::pass_on(&tx, a.shortcut_id(), ev);
    }
    Ok(())
}

/// Bind or close the game's session for whether it should be bound now (`Layout::ByScope` and
/// the game in front), from the current shortcuts. A bind that failed is tried again here, on the
/// next change.
async fn reconcile_game(gs: &GlobalShortcuts, bound: &mut Bound) {
    let wanted = bound.layout == Layout::ByScope && bound.game_in_front;
    let (_, game) = parts(bound.layout, super::shortcuts());
    match (wanted, bound.game.take()) {
        (true, Some(old)) if old.names == names(&game) => bound.game = Some(old),
        (true, Some(old)) => bound.game = rebind_part(gs, &old.session, &game).await,
        (true, None) => {
            bound.game = bind_part(gs, &game).await.inspect_err(|e| log::error!("switching the game's shortcuts on: {e:#}")).ok()
        }
        (false, Some(old)) => close(old).await,
        (false, None) => {}
    }
}

/// Switch the game's shortcuts on while the game is in front, and off while it isn't
/// (`Layout::ByScope`).
pub async fn set_game_in_front(in_front: bool) {
    let Some(sc) = SHORTCUTS.get() else { return };
    let mut bound = sc.bound.lock().await;
    bound.game_in_front = in_front;
    reconcile_game(&sc.gs, &mut bound).await;
}

/// Bind the shortcuts again when the player's chat commands changed (added, deleted or edited): a
/// session's shortcuts are bound once, so a part whose shortcuts changed goes into a new one.
/// Returns the ids no longer among the shortcuts.
///
/// The old session is closed first: closing it after the new one is bound could switch off the
/// ids both have (KDE's portal marks a closed session's shortcuts inactive). The keys themselves
/// stay in the desktop's settings.
pub async fn rebind() -> Vec<String> {
    let Some(sc) = SHORTCUTS.get() else { return Vec::new() };
    let all = super::shortcuts();
    let mut bound = sc.bound.lock().await;
    let (anywhere, _) = parts(bound.layout, all.clone());
    if bound.anywhere.names != names(&anywhere) {
        match rebind_part(&sc.gs, &bound.anywhere.session, &anywhere).await {
            Some(part) => bound.anywhere = part,
            None => return Vec::new(),
        }
    }
    reconcile_game(&sc.gs, &mut bound).await;
    let ids: Vec<String> = all.iter().map(|s| s.id.clone()).collect();
    let removed = bound.ids.iter().filter(|id| !ids.contains(id)).cloned().collect();
    bound.ids = ids;
    removed
}

/// Close `session` and bind `shortcuts` in a new one, or None when that fails.
async fn rebind_part(gs: &GlobalShortcuts, session: &Session<GlobalShortcuts>, shortcuts: &[Shortcut]) -> Option<Part> {
    if let Err(e) = session.close().await {
        log::warn!("closing the previous shortcuts session: {e:#}");
    }
    bind_part(gs, shortcuts)
        .await
        .inspect_err(|e| log::error!("binding the changed shortcuts, they work again after a restart: {e:#}"))
        .ok()
}

/// Current triggers as the portal describes them ("Ctrl+D"), by shortcut id.
pub async fn triggers() -> Result<std::collections::HashMap<String, String>> {
    let sc = SHORTCUTS.get().context("Global shortcuts portal not connected")?;
    let bound = sc.bound.lock().await;
    let mut triggers = std::collections::HashMap::new();
    for part in std::iter::once(&bound.anywhere).chain(&bound.game) {
        let list = sc.gs.list_shortcuts(&part.session, Default::default()).await?.response()?;
        triggers.extend(list.shortcuts().iter().map(|s| (s.id().to_string(), s.trigger_description().to_string())));
    }
    Ok(triggers)
}

/// Open the portal's shortcut editor; false when it has none (Hyprland binds them in its
/// config, older portals lack ConfigureShortcuts).
pub async fn configure() -> bool {
    match SHORTCUTS.get() {
        Some(sc) => sc.gs.configure_shortcuts(&sc.bound.lock().await.anywhere.session, None, Default::default()).await.is_ok(),
        None => false,
    }
}

/// The keys are set in the desktop's own shortcut editor.
pub fn bind_help() -> BindHelp {
    BindHelp { text: "Your desktop manages these shortcuts.".into(), snippet: String::new(), desktop_editor: true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde_binds_the_game_shortcuts_apart_and_other_desktops_all_together() {
        let ids = |list: &[Shortcut]| list.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
        let all = crate::shortcut_list::all(&[]);
        let (always, game) = parts(Layout::One, all.clone());
        assert_eq!((always.len(), game.len()), (all.len(), 0), "one session, one permission dialog");
        let (always, game) = parts(Layout::ByScope, all);
        assert_eq!(ids(&always), ["hide-overlay", "toggle-game", "currency", "manual-check", "settings"]);
        assert!(ids(&game).starts_with(&["price-check".to_string(), "item-info".to_string(), "paste-stash-search".to_string()]));
        assert!(game.iter().all(|s| s.scope == Scope::Game));
    }

    #[test]
    fn copies_of_one_press_count_once_and_real_presses_each_count() {
        let mut presses = Presses::default();
        let t0 = Instant::now();
        let at = |ms| t0 + Duration::from_millis(ms);
        assert!(presses.is_new("hideout", at(0)));
        assert!(!presses.is_new("hideout", at(0)), "KDE's copy, the same moment");
        assert!(!presses.is_new("hideout", at(5)), "a copy a little late");
        assert!(presses.is_new("hideout", at(80)), "a quick double-tap is two presses");
        assert!(presses.is_new("price-check", at(81)), "another shortcut right after");
        assert!(presses.is_new("hideout", at(82)), "and back: not a copy of the press before it");
    }
}

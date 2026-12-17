//! Global hotkeys: registered through the GlobalShortcuts portal where there is one (on KDE
//! also listed and edited in our own settings window through kglobalaccel, on Hyprland in a file
//! of binds its config sources), and elsewhere bound by the user to `lootingglass trigger <id>`
//! commands.

mod command;
mod game_focus;
mod hyprland_config;
mod kglobalaccel;
mod portal;

use super::facts::Facts;
use super::select::Role;
use crate::Event;
use crate::config::Config;
use crate::platform::qt_keys::key_text;
use crate::platform::{BindHelp, ShortcutCheck, ShortcutList, shortcut_press};
use crate::shortcut_list::{self, Shortcut, ShortcutRow};
use anyhow::{Result, bail};

/// Every shortcut, with the player's current chat commands.
fn shortcuts() -> Vec<Shortcut> {
    shortcut_list::all(&Config::current().chat.commands)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcuts {
    /// KDE: the portal's shortcuts, read and edited here through kglobalaccel (a decorator over
    /// `Portal`).
    KGlobalAccel,
    /// Hyprland: the portal's shortcuts, bound in its config by the user or in a file of ours
    /// that it sources.
    HyprlandConfig,
    /// The portal's shortcuts, edited in the desktop's own shortcut settings.
    Portal,
    /// Keys the user binds to `lootingglass trigger <id>` in the window manager's config (Sway
    /// `bindsym`, Umbriel `[keybinds]`). Every window manager can run a command on a key, so
    /// this works wherever there's no portal.
    Command,
}

impl Role for Shortcuts {
    const PRIORITY: &'static [Self] = &[Self::KGlobalAccel, Self::HyprlandConfig, Self::Portal, Self::Command];

    fn available(self, facts: &Facts) -> bool {
        let portal = facts.global_shortcuts_portal.is_some();
        match self {
            // KWin's portal backend is what stores our shortcuts in kglobalaccel.
            Self::KGlobalAccel => portal && facts.kwin && facts.kglobalaccel,
            Self::HyprlandConfig => portal && facts.hyprland_ipc,
            Self::Portal => portal,
            Self::Command => true,
        }
    }
}

/// Pass on the press of the shortcut with this id. An id we don't know (a typo in the window
/// manager's config, or a chat command deleted after its key was bound) is logged and dropped.
fn pass_on(tx: &async_channel::Sender<Event>, id: &str) {
    match event_in(&shortcuts(), id) {
        Some(event) => shortcut_press::pass_on(tx, id, event),
        None => log::warn!("shortcut {id:?} pressed, but Looting Glass has no shortcut by that name"),
    }
}

fn event_in(shortcuts: &[Shortcut], id: &str) -> Option<Event> {
    shortcuts.iter().find(|shortcut| shortcut.id == id).map(|shortcut| shortcut.event.clone())
}

/// The `keys` of shortcuts that are among `shortcuts`, with them. A key recorded for one of the
/// player's chat commands that was deleted before Save is left out, and logged.
fn known<'a>(shortcuts: &'a [Shortcut], keys: &[(String, i32)]) -> Vec<(&'a Shortcut, i32)> {
    keys.iter()
        .filter_map(|(id, key)| {
            let shortcut = shortcuts.iter().find(|shortcut| shortcut.id == *id);
            if shortcut.is_none() {
                log::warn!("not setting keys for {id}, which is no longer a shortcut");
            }
            Some((shortcut?, *key))
        })
        .collect()
}

/// `id` is one of `shortcuts`; otherwise an error that lists them.
fn check_id(shortcuts: &[Shortcut], id: &str) -> Result<()> {
    if event_in(shortcuts, id).is_none() {
        let ids: Vec<&str> = shortcuts.iter().map(|shortcut| shortcut.id.as_str()).collect();
        bail!("Unknown shortcut {id:?}. Use one of: {}.", ids.join(", "));
    }
    Ok(())
}

/// Hand the shortcut `id` to the running instance, for `lootingglass trigger <id>`. Blocking.
pub fn trigger(id: &str) -> Result<()> {
    check_id(&shortcuts(), id)?;
    command::send(id)
}

impl Shortcuts {
    /// Register the shortcuts and forward their activations until the portal closes.
    pub async fn run(self, tx: async_channel::Sender<Event>) -> Result<()> {
        match self {
            Self::KGlobalAccel => {
                // 0.8/0.9 had a separate map check shortcut; maps are now checked by the price check.
                let _ = kglobalaccel::forget("map-check").await;
                // Bound before the game's focus is applied to them.
                portal::bind(portal::Layout::ByScope).await?;
                // Changes go through a channel to one task, so they're applied in order: a quick
                // alt-tab out and back mustn't end with the game's shortcuts off in the game.
                let (changed, mut changes) = tokio::sync::watch::channel(true);
                tokio::spawn(async move {
                    while changes.changed().await.is_ok() {
                        let in_front = *changes.borrow_and_update();
                        portal::set_game_in_front(in_front).await;
                    }
                });
                tokio::spawn(async move {
                    let watched = game_focus::watch(|in_front| {
                        log::debug!("game {}", if in_front { "in front" } else { "in the background" });
                        changed.send_replace(in_front);
                    });
                    if let Err(e) = watched.await {
                        log::warn!("watching whether the game is in front, so its shortcuts stay on: {e:#}");
                    }
                });
                portal::run(tx).await
            }
            Self::HyprlandConfig => {
                // Written again if it went missing while we weren't running.
                if let Err(e) = hyprland_config::restore().await {
                    log::warn!("Hyprland shortcut file: {e:#}");
                }
                portal::run(tx).await
            }
            Self::Portal => portal::run(tx).await,
            Self::Command => command::run(tx).await,
        }
    }

    /// How the settings window and the docs name it.
    pub fn label(self) -> &'static str {
        match self {
            Self::KGlobalAccel => "KDE shortcuts",
            Self::HyprlandConfig => "Hyprland config",
            Self::Portal => "portal",
            Self::Command => "command",
        }
    }

    /// Our shortcuts and their keys, for the settings window.
    pub async fn list(self) -> ShortcutList {
        match self {
            Self::KGlobalAccel => match kglobalaccel::list().await {
                Ok(bound) => ShortcutList {
                    editable_here: true,
                    game_only: true,
                    bind_help: kglobalaccel::bind_help(),
                    rows: rows(|id| {
                        let keys = bound.iter().find(|(i, ..)| i == id).map(|(.., k)| k.as_slice()).unwrap_or_default();
                        keys.iter().map(|k| key_text(*k)).collect::<Vec<_>>().join(", ")
                    }),
                    ..Default::default()
                },
                Err(e) => {
                    log::info!("kglobalaccel unavailable, using the portal's shortcut editor: {e:#}");
                    portal_list(portal::bind_help()).await
                }
            },
            Self::HyprlandConfig => hyprland_config::list().await,
            Self::Portal => portal_list(portal::bind_help()).await,
            // The keys live in the window manager's config, which we don't read.
            Self::Command => ShortcutList { bind_help: command::bind_help(), rows: rows(|_| String::new()), ..Default::default() },
        }
    }

    /// Bind each shortcut id in `keys` to its key (a Qt key combination, 0 = none), taking a
    /// key from another shortcut that uses it where the desktop can.
    pub async fn set(self, keys: &[(String, i32)]) -> Result<()> {
        let all = shortcuts();
        let keys = known(&all, keys);
        match self {
            Self::KGlobalAccel => {
                // Each key on its own: one that fails doesn't keep the rest from being set.
                let mut first_error = None;
                for (shortcut, key) in keys {
                    if let Err(e) = kglobalaccel::set(&shortcut.id, &shortcut.description, key, true).await {
                        log::warn!("setting shortcut {}: {e:#}", shortcut.id);
                        first_error.get_or_insert(e);
                    }
                }
                first_error.map_or(Ok(()), Err)
            }
            Self::HyprlandConfig => hyprland_config::set(&keys).await,
            Self::Portal | Self::Command => bail!("This desktop's shortcuts can't be changed from Looting Glass."),
        }
    }

    /// How `key` reads ("Ctrl+D") and who else uses it, before it's saved.
    pub async fn check(self, id: &str, key: i32) -> ShortcutCheck {
        match self {
            Self::KGlobalAccel => {
                let conflict = match kglobalaccel::conflict(id, key).await {
                    Ok(c) => c.unwrap_or_default(),
                    Err(e) => format!("Couldn't check the key: {e:#}"),
                };
                ShortcutCheck { id: id.into(), key, keys: key_text(key), conflict, ..Default::default() }
            }
            Self::HyprlandConfig => hyprland_config::check(id, key),
            // Nothing records keys there.
            Self::Portal | Self::Command => ShortcutCheck { id: id.into(), key, ..Default::default() },
        }
    }

    /// Keep the shortcuts' binds in the file at the place the user chose (`path`, "~/" for home).
    pub async fn use_file(self, path: &str) -> Result<()> {
        match self {
            Self::HyprlandConfig => hyprland_config::use_file(path).await,
            Self::KGlobalAccel | Self::Portal | Self::Command => bail!("This desktop doesn't keep shortcuts in a file of Looting Glass's."),
        }
    }

    /// Pause global shortcuts while a new key combination is being recorded.
    pub async fn block(self, on: bool) {
        if self == Self::KGlobalAccel
            && let Err(e) = kglobalaccel::block(on).await
        {
            log::warn!("kglobalaccel blockGlobalShortcuts: {e:#}");
        }
    }

    /// The config changed: register the shortcuts anew where the player's chat commands changed
    /// which there are.
    pub async fn reload(self) {
        match self {
            Self::KGlobalAccel => {
                // A deleted command's keys would stay bound in KDE's settings otherwise.
                for id in portal::rebind().await {
                    if let Err(e) = kglobalaccel::forget(&id).await {
                        log::warn!("forgetting shortcut {id}: {e:#}");
                    }
                }
            }
            Self::HyprlandConfig => {
                portal::rebind().await;
                // A deleted chat command's bind leaves the file.
                if let Err(e) = hyprland_config::sync().await {
                    log::warn!("Hyprland shortcut file: {e:#}");
                }
            }
            Self::Portal => {
                portal::rebind().await;
            }
            // The window manager runs `lootingglass trigger <id>`, which looks the id up anew.
            Self::Command => {}
        }
    }

    /// Open the desktop's shortcut editor.
    pub async fn configure(self) {
        if !portal::configure().await && self == Self::KGlobalAccel {
            let _ = std::process::Command::new("systemsettings").arg("kcm_keys").spawn();
        }
    }
}

/// One row per shortcut, in settings order, with the keys `keys_of` gives for its id.
fn rows(keys_of: impl Fn(&str) -> String) -> Vec<ShortcutRow> {
    ShortcutRow::list(&Config::current().chat.commands, |shortcut| keys_of(&shortcut.id))
}

/// Config lines for `shortcuts`, one each in their order (`commented`).
fn snippet<'a>(shortcuts: impl IntoIterator<Item = &'a Shortcut>, comment: &str, line: impl Fn(&Shortcut) -> String) -> String {
    shortcuts.into_iter().map(|shortcut| commented(&line(shortcut), comment, shortcut)).collect::<Vec<_>>().join("\n")
}

/// A config line for `shortcut`, with its description as a comment that starts with `comment`
/// ("#", or "--" in Lua).
fn commented(line: &str, comment: &str, shortcut: &Shortcut) -> String {
    format!("{line}   {comment} {}", shortcut.description)
}

/// The portal's shortcuts and their keys, with `bind_help` saying how to bind them.
async fn portal_list(bind_help: BindHelp) -> ShortcutList {
    match portal::triggers().await {
        Ok(triggers) => ShortcutList { bind_help, rows: rows(|id| triggers.get(id).cloned().unwrap_or_default()), ..Default::default() },
        Err(e) => ShortcutList { bind_help, rows: rows(|_| String::new()), error: format!("{e:#}"), ..Default::default() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_ids_have_their_event() {
        let list = shortcut_list::all(&[]);
        assert!(matches!(event_in(&list, "price-check"), Some(Event::PriceCheck)));
        assert!(matches!(event_in(&list, "hide-overlay"), Some(Event::HideOverlay)));
        assert_eq!(event_in(&list, "hideout"), Some(Event::Chat("hideout".into())));
    }

    #[test]
    fn unknown_ids_have_none() {
        let list = shortcut_list::all(&[]);
        for id in ["", "map-check", "Price-Check", "price-check\n", "chat-1"] {
            assert!(event_in(&list, id).is_none(), "{id:?}");
        }
    }

    #[test]
    fn keys_of_deleted_shortcuts_are_left_out_and_the_rest_kept() {
        let list = shortcut_list::all(&[]);
        let keys = [("chat-1".to_string(), 0x0100_0034), ("price-check".to_string(), 0x0400_0046), ("hideout".to_string(), 0)];
        let kept: Vec<(&str, i32)> = known(&list, &keys).into_iter().map(|(shortcut, key)| (shortcut.id.as_str(), key)).collect();
        assert_eq!(kept, [("price-check", 0x0400_0046), ("hideout", 0)]);
    }

    #[test]
    fn unknown_ids_are_refused_with_the_known_ones() {
        let e = check_id(&shortcut_list::all(&[]), "pricecheck").unwrap_err().to_string();
        assert!(e.starts_with("Unknown shortcut \"pricecheck\". Use one of: price-check, item-info,"), "{e}");
    }
}

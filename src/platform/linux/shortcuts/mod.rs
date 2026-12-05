//! Global hotkeys: registered through the GlobalShortcuts portal where there is one (on KDE
//! also listed and edited in our own settings window through kglobalaccel), and elsewhere bound
//! by the user to `lootingglass trigger <id>` commands.

mod command;
mod hyprland_config;
mod kglobalaccel;
mod portal;

use super::facts::Facts;
use super::hyprland;
use super::select::Role;
use crate::Event;
use crate::platform::{BindHelp, ShortcutCheck, ShortcutList, ShortcutRow};
use crate::shortcut_list::{self, Shortcut};
use anyhow::{Result, bail};

/// Every shortcut, with the player's current chat commands.
fn shortcuts() -> Vec<Shortcut> {
    shortcut_list::all(&crate::config().chat.commands)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcuts {
    /// KDE: the portal's shortcuts, read and edited here through kglobalaccel (a decorator over
    /// `Portal`).
    KGlobalAccel,
    /// Hyprland: the portal's shortcuts, bound by the user in its config.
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

/// What the shortcut with this id asks the app to do.
fn event(id: &str) -> Option<Event> {
    event_in(&shortcuts(), id)
}

fn event_in(shortcuts: &[Shortcut], id: &str) -> Option<Event> {
    shortcuts.iter().find(|shortcut| shortcut.id == id).map(|shortcut| shortcut.event.clone())
}

fn find(id: &str) -> Option<Shortcut> {
    shortcuts().into_iter().find(|shortcut| shortcut.id == id)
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
                portal::run(tx).await
            }
            Self::HyprlandConfig | Self::Portal => portal::run(tx).await,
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
                    bind_help: kglobalaccel::bind_help(),
                    rows: rows(|id| {
                        let keys = bound.iter().find(|(i, ..)| i == id).map(|(.., k)| k.as_slice()).unwrap_or_default();
                        keys.iter().map(|k| kglobalaccel::key_text(*k)).collect::<Vec<_>>().join(", ")
                    }),
                    error: String::new(),
                },
                Err(e) => {
                    log::info!("kglobalaccel unavailable, using the portal's shortcut editor: {e:#}");
                    portal_list(portal::bind_help()).await
                }
            },
            Self::HyprlandConfig => portal_list(hyprland_config::bind_help(hyprland::syntax().await)).await,
            Self::Portal => portal_list(portal::bind_help()).await,
            // The keys live in the window manager's config, which we don't read.
            Self::Command => ShortcutList { bind_help: command::bind_help(), rows: rows(|_| String::new()), ..Default::default() },
        }
    }

    /// Bind `key` (a Qt key combination, 0 = none) to shortcut `id`, taking it from another
    /// shortcut that uses it.
    pub async fn set(self, id: &str, key: i32) -> Result<()> {
        if self != Self::KGlobalAccel {
            bail!("This desktop's shortcuts can't be changed from Looting Glass.");
        }
        let Some(shortcut) = find(id) else {
            bail!("unknown shortcut {id}");
        };
        kglobalaccel::set(id, &shortcut.description, key, true).await
    }

    /// How `key` reads ("Ctrl+D") and who else uses it, before it's saved.
    pub async fn check(self, id: &str, key: i32) -> ShortcutCheck {
        if self != Self::KGlobalAccel {
            return unchecked(id, key);
        }
        let conflict = match kglobalaccel::conflict(id, key).await {
            Ok(c) => c.unwrap_or_default(),
            Err(e) => format!("Couldn't check the key: {e:#}"),
        };
        ShortcutCheck {
            id: id.into(),
            key,
            keys: if key == 0 { String::new() } else { kglobalaccel::key_text(key) },
            conflict,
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
            Self::HyprlandConfig | Self::Portal => {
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

/// A recorded key, passed back as it is where nothing can check it.
fn unchecked(id: &str, key: i32) -> ShortcutCheck {
    ShortcutCheck { id: id.into(), key, ..Default::default() }
}

/// One row per shortcut, in settings order, with the keys `keys_of` gives for its id.
fn rows(keys_of: impl Fn(&str) -> String) -> Vec<ShortcutRow> {
    crate::platform::shortcut_rows(&crate::config().chat.commands, |shortcut| keys_of(&shortcut.id))
}

/// Config lines for our shortcuts, one per shortcut in settings order, each with its
/// description as a comment that starts with `comment` ("#", or "--" in Lua).
fn snippet(comment: &str, line: impl Fn(&Shortcut) -> String) -> String {
    shortcuts().iter().map(|shortcut| format!("{}   {comment} {}", line(shortcut), shortcut.description)).collect::<Vec<_>>().join("\n")
}

/// The portal's shortcuts and their keys, with `bind_help` saying how to bind them.
async fn portal_list(bind_help: BindHelp) -> ShortcutList {
    match portal::triggers().await {
        Ok(triggers) => ShortcutList {
            bind_help,
            rows: rows(|id| triggers.get(id).cloned().unwrap_or_default()),
            ..Default::default()
        },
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
    fn unknown_ids_are_refused_with_the_known_ones() {
        let e = check_id(&shortcut_list::all(&[]), "pricecheck").unwrap_err().to_string();
        assert!(e.starts_with("Unknown shortcut \"pricecheck\". Use one of: price-check, item-info,"), "{e}");
    }
}

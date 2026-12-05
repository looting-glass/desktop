//! Keys through the RemoteDesktop portal's keyboard (keyboard only, no screen sharing): Ctrl+C,
//! and chat lines.

use super::{KEY_ENTER, KEY_GAP, KEY_LEFTCTRL};
use crate::chat;
use anyhow::{Context, Result};
use ashpd::desktop::{
    PersistMode, Session,
    remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions},
};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::Mutex;

struct Keyboard {
    rd: RemoteDesktop,
    session: Session<RemoteDesktop>,
}
static KEYBOARD: Mutex<Option<Keyboard>> = Mutex::const_new(None);

fn token_path() -> PathBuf {
    dirs::state_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("lootingglass/remote-desktop.token")
}

async fn open_keyboard() -> Result<Keyboard> {
    let rd = RemoteDesktop::new().await?;
    let session = rd.create_session(Default::default()).await?;
    let token = std::fs::read_to_string(token_path()).ok();
    rd.select_devices(
        &session,
        SelectDevicesOptions::default()
            .set_devices(DeviceType::KEYBOARD)
            .set_persist_mode(PersistMode::ExplicitlyRevoked)
            .set_restore_token(token.as_deref()),
    )
    .await?;
    let started = rd.start(&session, None, Default::default()).await?.response()?;
    if let Some(t) = started.restore_token() {
        let p = token_path();
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = std::fs::write(p, t);
    }
    Ok(Keyboard { rd, session })
}

/// A key event as the portal takes it: a key by its evdev code (a position on the keyboard), or the
/// key that types a keysym in the player's layout; or a pause between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    Code(u32, bool),
    Sym(u32, bool),
    Wait(Duration),
}

/// Ctrl and a letter (its keysym, `'c'` is 0x63). Ctrl goes by position, which is the same on
/// every layout; the letter by keysym, since its position isn't (the A key is Q on AZERTY, and C
/// is J on Dvorak).
fn ctrl_chord(letter: char) -> [Key; 4] {
    let sym = u32::from(letter);
    [Key::Code(KEY_LEFTCTRL, true), Key::Sym(sym, true), Key::Sym(sym, false), Key::Code(KEY_LEFTCTRL, false)]
}

/// Why pressing `keys` stopped: before the first key (the session was gone, so trying again on a
/// new one is safe), or partway through (trying again would press some keys twice).
enum Stopped {
    BeforeFirstKey(anyhow::Error),
    Partway(anyhow::Error),
}

async fn press(kb: &Keyboard, keys: &[Key]) -> Result<(), Stopped> {
    let state = |pressed| if pressed { KeyState::Pressed } else { KeyState::Released };
    let mut pressed_any = false;
    for &key in keys {
        let sent = match key {
            Key::Code(code, pressed) => kb.rd.notify_keyboard_keycode(&kb.session, code as i32, state(pressed), Default::default()).await,
            Key::Sym(sym, pressed) => kb.rd.notify_keyboard_keysym(&kb.session, sym as i32, state(pressed), Default::default()).await,
            Key::Wait(pause) => {
                tokio::time::sleep(pause).await;
                continue;
            }
        };
        match sent {
            Ok(()) => pressed_any = true,
            Err(e) if pressed_any => return Err(Stopped::Partway(e.into())),
            Err(e) => return Err(Stopped::BeforeFirstKey(e.into())),
        }
        tokio::time::sleep(KEY_GAP).await;
    }
    Ok(())
}

/// Send Ctrl+C to the focused window.
pub async fn send_copy() -> Result<()> {
    send(&ctrl_chord('c')).await
}

/// Send a chat line's steps to the focused window.
pub async fn send_chat(steps: &[chat::Step]) -> Result<()> {
    send(&chat_keys(steps)).await
}

/// The portal key events for a chat line's steps.
fn chat_keys(steps: &[chat::Step]) -> Vec<Key> {
    steps
        .iter()
        .flat_map(|step| match step {
            chat::Step::Wait(pause) => vec![Key::Wait(*pause)],
            chat::Step::Enter => vec![Key::Code(KEY_ENTER, true), Key::Code(KEY_ENTER, false)],
            chat::Step::SelectAll => ctrl_chord('a').to_vec(),
            chat::Step::Paste => ctrl_chord('v').to_vec(),
        })
        .collect()
}

/// Press `keys` in the focused window. First use shows KDE's "allow remote control" dialog;
/// afterwards the grant is restored silently from the saved token. A session found gone before
/// the first key is opened again, once; one lost partway isn't retried, since that would send
/// part of a chat line and then all of it.
async fn send(keys: &[Key]) -> Result<()> {
    let mut guard = KEYBOARD.lock().await;
    for attempt in 0..2 {
        if guard.is_none() {
            *guard = Some(open_keyboard().await.context("RemoteDesktop portal refused keyboard access")?);
        }
        match press(guard.as_ref().unwrap(), keys).await {
            Ok(()) => return Ok(()),
            Err(Stopped::BeforeFirstKey(e)) if attempt == 0 => {
                log::warn!("keyboard session lost, reconnecting: {e}");
                *guard = None;
            }
            Err(Stopped::BeforeFirstKey(e) | Stopped::Partway(e)) => {
                *guard = None;
                return Err(e.context("The keyboard session ended while sending keys"));
            }
        }
    }
    unreachable!()
}

/// Open the keyboard session up front: the first key event on a fresh session can get lost,
/// and opening it on the first price check delays that check.
pub async fn warm_up() {
    let mut guard = KEYBOARD.lock().await;
    if guard.is_none() {
        match open_keyboard().await {
            Ok(kb) => *guard = Some(kb),
            Err(e) => log::warn!("keyboard portal: {e:#}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::KEY_LEFTCTRL;
    use super::*;

    #[test]
    fn chat_lines_are_pasted_between_enter_presses_with_letters_by_keysym() {
        let keys = chat_keys(&chat::chat_steps("/a").unwrap());
        let code = |c, p| Key::Code(c, p);
        assert_eq!(
            keys,
            [
                Key::Wait(chat::KEYS_LET_GO),
                code(KEY_ENTER, true), code(KEY_ENTER, false),
                Key::Wait(chat::CHAT_OPENS),
                code(KEY_LEFTCTRL, true), Key::Sym(0x61, true), Key::Sym(0x61, false), code(KEY_LEFTCTRL, false),
                code(KEY_LEFTCTRL, true), Key::Sym(0x76, true), Key::Sym(0x76, false), code(KEY_LEFTCTRL, false),
                code(KEY_ENTER, true), code(KEY_ENTER, false),
            ]
        );
    }
}

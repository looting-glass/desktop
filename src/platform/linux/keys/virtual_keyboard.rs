//! Keys through a `zwp_virtual_keyboard_v1` keyboard, which Sway, Umbriel, Hyprland and other
//! wlroots-style compositors offer to any client: Ctrl+C, and the keys that paste into it.
//! EXPERIMENTAL, not yet tested with the game.

use super::{COPY_CHORD, KEY_ENTER, KEY_GAP, KEY_RIGHTCTRL, PASTE_CHORD, SELECT_ALL_CHORD};
use crate::game_paste::Step as PasteStep;
use anyhow::{Context, Result};
use rustix::fs::{MemfdFlags, memfd_create};
use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::time::{Duration, Instant};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_keyboard::KeymapFormat, wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

/// A virtual keyboard brings its own keymap. This one has just the two keys we press, mapped to
/// Ctrl and C whatever the user's layout, so the game gets Ctrl+C on Dvorak too. Keycodes are
/// evdev codes plus 8: `<RCTL>` is `KEY_RIGHTCTRL`, `<AB03>` is `KEY_C`.
const KEYMAP: &str = r#"xkb_keymap {
    xkb_keycodes "lootingglass" {
        minimum = 8;
        maximum = 255;
        <RCTL> = 105;
        <AB03> = 54;
    };
    xkb_types "lootingglass" { include "complete" };
    xkb_compatibility "lootingglass" { include "complete" };
    xkb_symbols "lootingglass" {
        key <RCTL> { [ Control_R ] };
        key <AB03> { [ c, C ] };
        modifier_map Control { <RCTL> };
    };
};
"#;

/// The keymap for pasting (`game_paste`): Ctrl, A and V (for Ctrl+A and Ctrl+V) and Enter, whatever
/// the user's layout.
const PASTE_KEYMAP: &str = r#"xkb_keymap {
    xkb_keycodes "lootingglass" {
        minimum = 8;
        maximum = 255;
        <RCTL> = 105;
        <RTRN> = 36;
        <AC01> = 38;
        <AB04> = 55;
    };
    xkb_types "lootingglass" { include "complete" };
    xkb_compatibility "lootingglass" { include "complete" };
    xkb_symbols "lootingglass" {
        key <RCTL> { [ Control_R ] };
        key <RTRN> { [ Return ] };
        key <AC01> { [ a, A ] };
        key <AB04> { [ v, V ] };
        modifier_map Control { <RCTL> };
    };
};
"#;

/// Control is the third of XKB's fixed real modifiers (Shift, Lock, Control, …).
const CONTROL_MASK: u32 = 1 << 2;

/// One key event, and the modifiers it leaves held, where it changes them.
#[derive(Debug, PartialEq, Eq)]
struct Step {
    key: u32,
    pressed: bool,
    modifiers: Option<u32>,
}

/// A Ctrl chord as virtual keyboard steps. Compositors that don't track modifiers from a virtual
/// keyboard's keys (Smithay's, for one) need them spelled out, so the game sees Ctrl held while
/// the other key goes down.
fn chord_steps(chord: [(u32, bool); 4]) -> impl Iterator<Item = Step> {
    chord.into_iter().map(|(key, pressed)| Step {
        key,
        pressed,
        modifiers: (key == KEY_RIGHTCTRL).then_some(if pressed { CONTROL_MASK } else { 0 }),
    })
}

fn copy_steps() -> impl Iterator<Item = Step> {
    chord_steps(COPY_CHORD)
}

/// What the keyboard does next: a key event, or a pause.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    Key(Step),
    Wait(Duration),
}

/// A paste's steps as actions on `PASTE_KEYMAP`'s keys.
fn paste_actions(steps: &[PasteStep]) -> Vec<Action> {
    let tap = |key| [Step { key, pressed: true, modifiers: None }, Step { key, pressed: false, modifiers: None }].map(Action::Key);
    steps
        .iter()
        .flat_map(|step| -> Vec<Action> {
            match step {
                PasteStep::Wait(pause) => vec![Action::Wait(*pause)],
                PasteStep::Enter => tap(KEY_ENTER).into(),
                PasteStep::SelectAll => chord_steps(SELECT_ALL_CHORD).map(Action::Key).collect(),
                PasteStep::Paste => chord_steps(PASTE_CHORD).map(Action::Key).collect(),
            }
        })
        .collect()
}

/// Nothing to receive: we only send requests.
struct NoEvents;

impl Dispatch<WlRegistry, GlobalListContents> for NoEvents {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(NoEvents: ignore WlSeat);
delegate_noop!(NoEvents: ZwpVirtualKeyboardManagerV1);
delegate_noop!(NoEvents: ZwpVirtualKeyboardV1);

/// Send Ctrl+C to the focused window. Blocking.
pub fn send_copy() -> Result<()> {
    send(KEYMAP, copy_steps().map(Action::Key))
}

/// Send a paste's steps to the focused window. Blocking.
pub fn send_steps(steps: &[PasteStep]) -> Result<()> {
    send(PASTE_KEYMAP, paste_actions(steps).into_iter())
}

/// Carry out `actions` on a virtual keyboard with `keymap`. Blocking.
fn send(keymap: &str, actions: impl Iterator<Item = Action>) -> Result<()> {
    let conn = Connection::connect_to_env().context("No Wayland connection to send keys through")?;
    let (globals, mut queue) = registry_queue_init::<NoEvents>(&conn)?;
    let qh = queue.handle();
    let seat: WlSeat = globals.bind(&qh, 1..=1, ())?;
    let manager: ZwpVirtualKeyboardManagerV1 = globals.bind(&qh, 1..=1, ())?;
    let keyboard = manager.create_virtual_keyboard(&seat, &qh, ());
    let file = keymap_file(keymap)?;
    keyboard.keymap(KeymapFormat::XkbV1.into(), file.as_fd(), keymap.len() as u32 + 1);

    let start = Instant::now();
    for action in actions {
        let step = match action {
            Action::Key(step) => step,
            Action::Wait(pause) => {
                std::thread::sleep(pause);
                continue;
            }
        };
        let time = u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX);
        keyboard.key(time, step.key, u32::from(step.pressed));
        if let Some(depressed) = step.modifiers {
            keyboard.modifiers(depressed, 0, 0, 0);
        }
        conn.flush()?;
        std::thread::sleep(KEY_GAP);
    }
    keyboard.destroy();
    // A refused keyboard shows up as a protocol error here rather than as silence.
    queue.roundtrip(&mut NoEvents).context("The compositor refused the virtual keyboard")?;
    Ok(())
}

/// `keymap` in an anonymous file, NUL-terminated as the protocol expects.
fn keymap_file(keymap: &str) -> Result<File> {
    let mut file = File::from(memfd_create("lootingglass-keymap", MemfdFlags::CLOEXEC)?);
    file.write_all(keymap.as_bytes())?;
    file.write_all(b"\0")?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::super::{KEY_A, KEY_C, KEY_V};
    use super::*;

    #[test]
    fn ctrl_is_held_while_c_is_pressed() {
        let step = |key, pressed, modifiers| Step { key, pressed, modifiers };
        assert_eq!(
            copy_steps().collect::<Vec<_>>(),
            [
                step(KEY_RIGHTCTRL, true, Some(CONTROL_MASK)),
                step(KEY_C, true, None),
                step(KEY_C, false, None),
                step(KEY_RIGHTCTRL, false, Some(0)),
            ]
        );
    }

    #[test]
    fn chat_lines_select_all_and_paste_with_ctrl_held() {
        let actions = paste_actions(&crate::chat::paste("/a").unwrap().steps);
        let key = |key, pressed, modifiers| Action::Key(Step { key, pressed, modifiers });
        assert_eq!(
            actions,
            [
                Action::Wait(crate::game_paste::KEYS_LET_GO),
                key(KEY_ENTER, true, None),
                key(KEY_ENTER, false, None),
                Action::Wait(crate::chat::CHAT_OPENS),
                key(KEY_RIGHTCTRL, true, Some(CONTROL_MASK)),
                key(KEY_A, true, None),
                key(KEY_A, false, None),
                key(KEY_RIGHTCTRL, false, Some(0)),
                key(KEY_RIGHTCTRL, true, Some(CONTROL_MASK)),
                key(KEY_V, true, None),
                key(KEY_V, false, None),
                key(KEY_RIGHTCTRL, false, Some(0)),
                key(KEY_ENTER, true, None),
                key(KEY_ENTER, false, None),
            ]
        );
    }

    #[test]
    fn paste_keymap_maps_its_keys_to_ctrl_a_v_and_enter() {
        for (name, code) in [("RCTL", KEY_RIGHTCTRL), ("RTRN", KEY_ENTER), ("AC01", KEY_A), ("AB04", KEY_V)] {
            assert!(PASTE_KEYMAP.contains(&format!("<{name}> = {};", code + 8)), "{name}");
        }
    }

    #[test]
    fn keymap_maps_the_chord_keys_to_ctrl_and_c() {
        assert!(KEYMAP.contains(&format!("<RCTL> = {};", KEY_RIGHTCTRL + 8)));
        assert!(KEYMAP.contains(&format!("<AB03> = {};", KEY_C + 8)));
    }
}

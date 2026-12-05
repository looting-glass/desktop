//! Keys through a `zwp_virtual_keyboard_v1` keyboard, which Sway, Umbriel, Hyprland and other
//! wlroots-style compositors offer to any client: Ctrl+C, and chat lines. EXPERIMENTAL, not yet
//! tested with the game.

use super::{COPY_CHORD, KEY_A, KEY_ENTER, KEY_GAP, KEY_LEFTCTRL, SELECT_ALL_CHORD};
use crate::chat;
use anyhow::{Context, Result, bail};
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
/// evdev codes plus 8: `<LCTL>` is `KEY_LEFTCTRL`, `<AB03>` is `KEY_C`.
const KEYMAP: &str = r#"xkb_keymap {
    xkb_keycodes "lootingglass" {
        minimum = 8;
        maximum = 255;
        <LCTL> = 37;
        <AB03> = 54;
    };
    xkb_types "lootingglass" { include "complete" };
    xkb_compatibility "lootingglass" { include "complete" };
    xkb_symbols "lootingglass" {
        key <LCTL> { [ Control_L ] };
        key <AB03> { [ c, C ] };
        modifier_map Control { <LCTL> };
    };
};
"#;

/// The keys a chat line is typed with start at this evdev code: well past Ctrl, A and Enter, and
/// with room for any line's distinct characters before XKB's last keycode (255, or evdev 247).
const FIRST_TYPED_KEY: u32 = 64;
const LAST_KEY: u32 = 247;

/// A keymap for sending `text` to the chat: Enter, Ctrl and A, and a key for each distinct
/// character of `text`, mapped straight to that character, so capitals and `/` need no Shift and
/// the player's layout doesn't matter. Returns the keymap and each character's evdev code.
fn chat_keymap(text: &str) -> Result<(String, Vec<(char, u32)>)> {
    let mut keys: Vec<(char, u32)> = Vec::new();
    for c in text.chars() {
        if !keys.iter().any(|&(k, _)| k == c) {
            let code = FIRST_TYPED_KEY + keys.len() as u32;
            if code > LAST_KEY {
                bail!("The chat command has too many different characters to type.");
            }
            keys.push((c, code));
        }
    }
    let codes: String = keys.iter().map(|(_, code)| format!("        <T{code}> = {};\n", code + 8)).collect();
    let symbols: String = keys.iter().map(|&(c, code)| format!("        key <T{code}> {{ [ U{:04X} ] }};\n", u32::from(c))).collect();
    let keymap = format!(
        r#"xkb_keymap {{
    xkb_keycodes "lootingglass" {{
        minimum = 8;
        maximum = 255;
        <LCTL> = {ctrl};
        <RTRN> = {enter};
        <AC01> = {a};
{codes}    }};
    xkb_types "lootingglass" {{ include "complete" }};
    xkb_compatibility "lootingglass" {{ include "complete" }};
    xkb_symbols "lootingglass" {{
        key <LCTL> {{ [ Control_L ] }};
        key <RTRN> {{ [ Return ] }};
        key <AC01> {{ [ a, A ] }};
{symbols}        modifier_map Control {{ <LCTL> }};
    }};
}};
"#,
        ctrl = KEY_LEFTCTRL + 8,
        enter = KEY_ENTER + 8,
        a = KEY_A + 8,
    );
    Ok((keymap, keys))
}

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
        modifiers: (key == KEY_LEFTCTRL).then_some(if pressed { CONTROL_MASK } else { 0 }),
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

/// A chat line's steps as actions on `chat_keymap`'s keys (`keys`: each character's code).
fn chat_actions(steps: &[chat::Step], keys: &[(char, u32)]) -> Vec<Action> {
    let tap = |key| [Step { key, pressed: true, modifiers: None }, Step { key, pressed: false, modifiers: None }].map(Action::Key);
    steps
        .iter()
        .flat_map(|step| -> Vec<Action> {
            match step {
                chat::Step::Wait(pause) => vec![Action::Wait(*pause)],
                chat::Step::Enter => tap(KEY_ENTER).into(),
                chat::Step::SelectAll => chord_steps(SELECT_ALL_CHORD).map(Action::Key).collect(),
                chat::Step::Type(text) => text
                    .chars()
                    .filter_map(|c| keys.iter().find(|&&(k, _)| k == c).map(|&(_, code)| code))
                    .flat_map(tap)
                    .collect(),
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

/// Send a chat line's steps to the focused window. Blocking.
pub fn send_chat(steps: &[chat::Step]) -> Result<()> {
    let text: String = steps.iter().filter_map(|s| if let chat::Step::Type(t) = s { Some(t.as_str()) } else { None }).collect();
    let (keymap, keys) = chat_keymap(&text)?;
    send(&keymap, chat_actions(steps, &keys).into_iter())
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
    use super::super::{KEY_A, KEY_C, KEY_ENTER};
    use super::*;

    #[test]
    fn ctrl_is_held_while_c_is_pressed() {
        let step = |key, pressed, modifiers| Step { key, pressed, modifiers };
        assert_eq!(
            copy_steps().collect::<Vec<_>>(),
            [
                step(KEY_LEFTCTRL, true, Some(CONTROL_MASK)),
                step(KEY_C, true, None),
                step(KEY_C, false, None),
                step(KEY_LEFTCTRL, false, Some(0)),
            ]
        );
    }

    #[test]
    fn chat_lines_press_each_characters_key_with_ctrl_held_for_select_all() {
        let (_, keys) = chat_keymap("/a").unwrap();
        let actions = chat_actions(&chat::chat_steps("/a").unwrap(), &keys);
        let key = |key, pressed, modifiers| Action::Key(Step { key, pressed, modifiers });
        assert_eq!(
            actions,
            [
                Action::Wait(chat::KEYS_LET_GO),
                key(KEY_ENTER, true, None), key(KEY_ENTER, false, None),
                Action::Wait(chat::CHAT_OPENS),
                key(KEY_LEFTCTRL, true, Some(CONTROL_MASK)), key(KEY_A, true, None), key(KEY_A, false, None), key(KEY_LEFTCTRL, false, Some(0)),
                key(64, true, None), key(64, false, None), key(65, true, None), key(65, false, None),
                key(KEY_ENTER, true, None), key(KEY_ENTER, false, None),
            ]
        );
    }

    #[test]
    fn chat_keymap_has_a_key_per_character() {
        let (keymap, keys) = chat_keymap("/afk").unwrap();
        assert_eq!(keys, [('/', 64), ('a', 65), ('f', 66), ('k', 67)]);
        assert!(keymap.contains("<T64> = 72;") && keymap.contains("key <T64> { [ U002F ] };"), "{keymap}");
        assert!(keymap.contains(&format!("<RTRN> = {};", KEY_ENTER + 8)) && keymap.contains("key <RTRN> { [ Return ] };"));
        assert!(keymap.contains(&format!("<AC01> = {};", KEY_A + 8)) && keymap.contains("modifier_map Control { <LCTL> };"));
    }

    #[test]
    fn repeated_characters_share_a_key_and_capitals_are_their_own() {
        let (_, keys) = chat_keymap("aAa").unwrap();
        assert_eq!(keys, [('a', 64), ('A', 65)]);
    }

    #[test]
    fn a_line_with_too_many_different_characters_is_refused() {
        let text: String = (0..200).filter_map(|i| char::from_u32(0x4e00 + i)).collect();
        assert!(chat_keymap(&text).is_err());
    }

    #[test]
    fn keymap_maps_the_chord_keys_to_ctrl_and_c() {
        assert!(KEYMAP.contains(&format!("<LCTL> = {};", KEY_LEFTCTRL + 8)));
        assert!(KEYMAP.contains(&format!("<AB03> = {};", KEY_C + 8)));
    }
}

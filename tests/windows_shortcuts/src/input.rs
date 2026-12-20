//! Keys and the mouse, through SendInput: the desktop takes them as it takes a player's.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};

/// Press `keys` together and let go: each goes down in order and comes up in reverse, as a
/// player presses Ctrl+D.
pub fn press(keys: &[VIRTUAL_KEY]) {
    let down = keys.iter().map(|&vk| key(vk, 0));
    let up = keys.iter().rev().map(|&vk| key(vk, KEYEVENTF_KEYUP));
    send(&down.chain(up).collect::<Vec<_>>());
}

/// Move the mouse by nothing. Windows lets a program bring a window to the front only when it
/// sent the latest input (SetForegroundWindow's remarks), and this is input that changes nothing.
pub fn nudge_mouse() {
    let mi = MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: MOUSEEVENTF_MOVE, time: 0, dwExtraInfo: 0 };
    send(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }]);
}

fn key(vk: VIRTUAL_KEY, flags: u32) -> INPUT {
    let ki = KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

fn send(inputs: &[INPUT]) {
    // SAFETY: `inputs` is a live slice of initialised INPUTs, and the count and size passed say
    // exactly that; SendInput only reads them.
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    assert_eq!(sent as usize, inputs.len(), "Windows blocked the input");
}

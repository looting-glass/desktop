//! Windows backend — EXPERIMENTAL, not yet tested with the game.
//!
//! - hotkeys:   RegisterHotKey on a dedicated thread; bindings live in config.toml
//!              (`[shortcuts]`) and are recorded in Looting Glass's own settings (`own_hotkeys`)
//! - copy_item: SendInput Ctrl+C to the game, then read the Win32 clipboard
//! - paste_into_game: a chat line or stash search into the game through the clipboard (Ctrl+V)
//! - focus:     SetForegroundWindow on the game window (class `POEWindowClass`), whose title
//!              tells the two games apart
//! - tray:      QSystemTrayIcon in cpp/main.cpp, calling back into `lootingglass_tray_*` below
//! - notify:    the tray icon's messages, shown as toasts
//! - overlay:   frameless always-on-top Qt::Tool window (cpp/tool_window_overlay.cpp); PoE must
//!              run in windowed fullscreen, exclusive fullscreen can't be overlaid

use super::{Copied, Platform, hotkey, own_hotkeys, shortcut_press};
use crate::Event;
use crate::config::{Config, Game};
use crate::game_paste::Paste;
use crate::platform::GameWindow;
use crate::shortcut_list::Shortcut;
use anyhow::{Context, Result, bail};
use std::ffi::{CString, c_char};
use std::future::Future;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use windows_sys::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MOD_NOREPEAT, RegisterHotKey, SendInput, UnregisterHotKey, VK_A, VK_C,
    VK_CONTROL, VK_RETURN, VK_V, VkKeyScanW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, FindWindowW, GetClassNameW, GetForegroundWindow, GetMessageW, GetWindowTextW, GetWindowThreadProcessId, MSG,
    PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetForegroundWindow, WINEVENT_OUTOFCONTEXT, WM_APP, WM_HOTKEY,
};

/// Window class of both PoE 1 and PoE 2.
const GAME_CLASS: &str = "POEWindowClass";
/// How long Windows takes to bring the game to the front before keys reach it.
const FOCUS_WAIT: Duration = Duration::from_millis(40);
/// Games often sample key state once per frame, so key events are spaced out by more than one.
const KEY_GAP: Duration = Duration::from_millis(25);
/// Posted to the hotkey thread to re-register hotkeys after the config changed.
const WM_RELOAD: u32 = WM_APP + 1;

static HOTKEY_THREAD: OnceLock<u32> = OnceLock::new();

/// This build's desktop (`Platform`), on Windows.
pub struct Windows;

impl Platform for Windows {
    async fn init() {}

    async fn run_shortcuts(tx: async_channel::Sender<Event>) -> Result<()> {
        // SAFETY (the thread's body): `msg` is a plain struct, valid zeroed, that this thread owns
        // and the message calls only write into; the other calls take only handles Windows gave
        // us, or nothing.
        std::thread::Builder::new().name("hotkeys".into()).spawn(move || unsafe {
            let mut msg: MSG = std::mem::zeroed();
            // Create this thread's message queue before anyone posts WM_RELOAD to it.
            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            let _ = HOTKEY_THREAD.set(GetCurrentThreadId());
            // SAFETY: `on_foreground` matches WINEVENTPROC and lives as long as the
            // program; out of context, its calls come through this thread's message loop below.
            let hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                std::ptr::null_mut(),
                Some(on_foreground),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if hook.is_null() {
                // Without word of the window in front, the game's hotkeys stay registered all along.
                log::warn!("can't follow the window in front, so the game's hotkeys work everywhere");
            } else {
                GAME_IN_FRONT.store(game_or_ours(GetForegroundWindow()), Ordering::SeqCst);
            }
            let mut shortcuts = register_all(0);
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                match msg.message {
                    WM_HOTKEY => {
                        if let Some(shortcut) = shortcuts.get(msg.wParam) {
                            shortcut_press::pass_on(&tx, &shortcut.id, shortcut.event.clone());
                        }
                    }
                    WM_RELOAD => shortcuts = register_all(shortcuts.len()),
                    _ => {}
                }
            }
        })?;
        Ok(())
    }

    /// Windows always works the same way: the app registers its own hotkeys and drives the game
    /// through the Win32 API.
    async fn desktop_info() -> super::DesktopInfo {
        let providers = [("Shortcuts", "Windows hotkeys"), ("Copy", "SendInput"), ("Focus", "Win32")];
        super::DesktopInfo::new("Windows", &providers, Vec::new())
    }

    /// Windows hotkeys are recorded in the settings window (`[shortcuts]` in the config).
    async fn shortcut_list() -> super::ShortcutList {
        let cfg = Config::current();
        let rows = crate::shortcut_list::ShortcutRow::list(&cfg.chat.commands, |s| cfg.shortcuts.keys(&s.id, s.default_keys));
        super::ShortcutList {
            editable_here: true,
            game_only: true,
            bind_help: super::BindHelp {
                text: "Click a shortcut and press the keys you want (Esc cancels, Backspace clears). Save applies them.".into(),
                ..Default::default()
            },
            rows,
            ..Default::default()
        }
    }

    async fn check_shortcut(id: &str, key: i32) -> super::ShortcutCheck {
        let cfg = Config::current();
        own_hotkeys::check(id, key, &cfg.shortcuts, &crate::shortcut_list::all(&cfg.chat.commands), &layout_key)
    }

    async fn set_shortcuts(keys: &[(String, i32)]) -> anyhow::Result<()> {
        Config::update(|c| {
            let shortcuts = crate::shortcut_list::all(&c.chat.commands);
            own_hotkeys::assign(&mut c.shortcuts, keys, &shortcuts, &layout_key);
        })
        .await
        .context("Couldn't save the shortcuts")?;
        Self::reload_shortcuts().await;
        Ok(())
    }

    async fn use_shortcut_file(_path: &str) -> anyhow::Result<()> {
        anyhow::bail!("Windows hotkeys are kept in Looting Glass's own config")
    }

    /// Lets the keys being recorded reach the settings window: Windows hands a registered
    /// hotkey to us before Qt sees it, so recording Alt+L while it's a shortcut would run that
    /// shortcut instead.
    async fn block_shortcuts(on: bool) {
        PAUSED.store(on, Ordering::SeqCst);
        Self::reload_shortcuts().await;
    }

    /// Hotkeys are edited directly in the settings window on Windows.
    async fn configure_shortcuts() {}

    async fn reload_shortcuts() {
        if let Some(&tid) = HOTKEY_THREAD.get() {
            // SAFETY: posts a message with no pointers to our own hotkey thread, which handles it.
            unsafe { PostThreadMessageW(tid, WM_RELOAD, 0, 0) };
        }
    }

    /// Windows registers its own hotkeys, so there's no `lootingglass trigger` to hand them over.
    fn trigger(_id: &str) -> Result<()> {
        bail!("On Windows, set hotkeys in Looting Glass's Settings → Shortcuts instead.")
    }

    /// A toast from the tray icon. Windows only tells us that *a* message was clicked, so a click
    /// sends the latest message's `on_click`.
    async fn notify(summary: &str, body: &str, on_click: Option<Event>) -> bool {
        let (Ok(title), Ok(body)) = (CString::new(summary), CString::new(body)) else {
            log::warn!("notification text contains a NUL byte: {summary:?}");
            return false;
        };
        let action = on_click.as_ref().and_then(tray_action).unwrap_or(NO_TRAY_ACTION);
        // SAFETY: both strings are NUL-terminated and live through the call; C++ copies them.
        unsafe { lootingglass_tray_notify(title.as_ptr(), body.as_ptr(), action) }
    }

    async fn copy_item() -> Result<Copied> {
        // Clear first so a missed keystroke can't silently return the previous item.
        tokio::task::spawn_blocking(clear_clipboard).await?;
        let window = focus_game_window();
        if window.is_none() {
            log::warn!("no game window to copy the item from");
        }
        tokio::time::sleep(FOCUS_WAIT).await;
        tokio::task::spawn_blocking(send_copy).await??;
        let text = super::game_clipboard::copied_text(WinClipboard).await?;
        Ok(Copied { text: text.replace("\r\n", "\n"), window })
    }

    /// The keys are pressed one at a time, once the game is in front.
    async fn paste_into_game<F>(paste_for: impl FnOnce(GameWindow) -> F) -> Result<()>
    where
        F: Future<Output = Result<Paste>>,
    {
        // The game's window once it has come to the front, or None.
        let focus = || async {
            let window = focus_game_window()?;
            tokio::time::sleep(FOCUS_WAIT).await;
            game_in_front().then_some(window)
        };
        super::game_clipboard::focused_paste(focus, paste_for, |Paste { text, steps }| {
            super::game_clipboard::with_text_on_clipboard(WinClipboard, text, press_steps(steps))
        })
        .await
    }

    async fn focus_game() {
        focus_game_window();
    }

    async fn spawn_tray(_game: Game) {}

    /// The tray menu reads the current game when it opens, nothing to push.
    async fn set_tray_game(_game: Game) {}

    async fn set_tray_update(version: Option<String>) {
        *TRAY_UPDATE.lock().unwrap() = version;
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ── Hotkeys ──────────────────────────────────────────────────────────────────

/// Hotkey id (index) → (keys, shortcut), for every shortcut (`shortcut_list`).
fn bindings() -> Vec<(String, Shortcut)> {
    let cfg = Config::current();
    crate::shortcut_list::all(&cfg.chat.commands).into_iter().map(|s| (cfg.shortcuts.keys(&s.id, s.default_keys), s)).collect()
}

/// Whether the game, or one of our own windows (the overlay has the keyboard after a check), is in
/// front: the game's hotkeys are registered only then, so elsewhere their keys stay the other
/// programs' (F5 reloads a web page).
static GAME_IN_FRONT: AtomicBool = AtomicBool::new(true);

/// Whether Settings is recording keys, which pauses every hotkey (`block_shortcuts`).
static PAUSED: AtomicBool = AtomicBool::new(false);

/// (Re-)register the configured hotkeys that are active now (`Scope::active`) for the current
/// thread, none while paused; returns every shortcut by hotkey id, so hotkey ids stay the same.
fn register_all(previous: usize) -> Vec<Shortcut> {
    for id in 0..previous {
        // SAFETY: plain values; unregistering an id this thread didn't register just fails.
        unsafe { UnregisterHotKey(std::ptr::null_mut(), id as i32) };
    }
    let paused = PAUSED.load(Ordering::SeqCst);
    let game_in_front = GAME_IN_FRONT.load(Ordering::SeqCst);
    let mut shortcuts = Vec::new();
    let mut registered = 0;
    for (id, (key, shortcut)) in bindings().into_iter().enumerate() {
        let active = shortcut.scope.active(game_in_front);
        shortcuts.push(shortcut);
        if paused || key.trim().is_empty() || !active {
            continue;
        }
        let Some((mods, vk)) = hotkey::parse(&key, &layout_key) else {
            log::warn!("invalid hotkey {key:?}");
            continue;
        };
        // SAFETY: plain values; a null window ties the hotkey to this thread's message queue.
        if unsafe { RegisterHotKey(std::ptr::null_mut(), id as i32, mods | MOD_NOREPEAT, vk) } == 0 {
            log::warn!("hotkey {key} is already taken by another application");
        } else {
            registered += 1;
        }
    }
    // One line each time the game comes to the front or leaves it (`on_foreground`) or the
    // shortcuts change, not per window switch. A press that never reached us then shows in the log
    // as the game's hotkeys being off at the time.
    log::info!("hotkeys registered: {registered}, {}", hotkeys_state(paused, game_in_front));
    shortcuts
}

/// Why the hotkeys registered are the ones they are, for the log.
fn hotkeys_state(paused: bool, game_in_front: bool) -> &'static str {
    match (paused, game_in_front) {
        (true, _) => "paused while Settings records keys",
        (false, true) => "game in front",
        (false, false) => "game not in front",
    }
}

/// The keyboard layout's virtual key for a character key, such as `,` or `ö`, or `None` where
/// the layout has no key for it (`hotkey::parse`).
fn layout_key(c: char) -> Option<u32> {
    let mut utf16 = [0u16; 2];
    let [unit] = c.encode_utf16(&mut utf16) else {
        return None;
    };
    // SAFETY: takes and returns plain values.
    let scan = unsafe { VkKeyScanW(*unit) };
    // The low byte is the key; the high byte the shift state it needs, which the recorded
    // modifiers already say.
    (scan != -1).then_some(u32::from(scan as u16 & 0xFF))
}

/// A window came to the front: re-register the hotkeys when that changes whether the game is in
/// front.
unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    let in_front = game_or_ours(hwnd);
    if GAME_IN_FRONT.swap(in_front, Ordering::SeqCst) != in_front
        && let Some(&tid) = HOTKEY_THREAD.get()
    {
        // SAFETY: posts a message with no pointers to our own hotkey thread, which handles it.
        unsafe { PostThreadMessageW(tid, WM_RELOAD, 0, 0) };
    }
}

/// Whether `hwnd` is the game's window or one of ours.
fn game_or_ours(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    let mut process = 0;
    // SAFETY: `hwnd` is a window handle Windows just gave us, and `process` outlives the call.
    unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
    // SAFETY: takes no arguments.
    window_class(hwnd) == GAME_CLASS || process == unsafe { GetCurrentProcessId() }
}

unsafe extern "C" {
    /// Shows a tray balloon, which Windows 10 and 11 turn into a toast (cpp/main.cpp). `action` is
    /// sent back through `lootingglass_tray_action` when it's clicked, or `NO_TRAY_ACTION`. False
    /// when there's no system tray.
    fn lootingglass_tray_notify(title: *const c_char, body: *const c_char, action: i32) -> bool;
}

// ── Sending keys: copying the item, pasting ──────────────────────────────────

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 } },
    }
}

/// Press `inputs`; `what` names them for the error ("Ctrl+C").
fn send_inputs(inputs: &[INPUT], what: &str) -> Result<()> {
    // SAFETY: `inputs` is a live slice of initialised INPUTs, and the count and size passed say
    // exactly that; SendInput only reads them.
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        bail!("Windows blocked the simulated {what} (is the game running as administrator?)");
    }
    Ok(())
}

/// Ctrl and the key `vk`, pressed and let go.
fn ctrl_chord(vk: u16) -> [INPUT; 4] {
    [key(VK_CONTROL, false), key(vk, false), key(vk, true), key(VK_CONTROL, true)]
}

fn send_copy() -> Result<()> {
    send_inputs(&ctrl_chord(VK_C), "Ctrl+C")
}

/// A paste's step as key presses; a pause has none.
fn step_inputs(step: &crate::game_paste::Step) -> Vec<INPUT> {
    use crate::game_paste::Step;
    match step {
        Step::Wait(_) => Vec::new(),
        Step::Enter => vec![key(VK_RETURN, false), key(VK_RETURN, true)],
        Step::SelectAll => ctrl_chord(VK_A).to_vec(),
        Step::Paste => ctrl_chord(VK_V).to_vec(),
    }
}

/// The Win32 clipboard, for pasting into the game.
#[derive(Clone, Copy)]
struct WinClipboard;

impl super::game_clipboard::TextClipboard for WinClipboard {
    fn read(self) -> Option<String> {
        read_clipboard()
    }
    fn write(self, text: &str) -> Result<()> {
        write_clipboard(text)
    }
    fn clear(self) {
        clear_clipboard()
    }
}

async fn press_steps(steps: Vec<crate::game_paste::Step>) -> Result<()> {
    for step in &steps {
        if let crate::game_paste::Step::Wait(pause) = step {
            tokio::time::sleep(*pause).await;
        }
        for input in step_inputs(step) {
            tokio::task::spawn_blocking(move || send_inputs(&[input], "keys")).await??;
            tokio::time::sleep(KEY_GAP).await;
        }
    }
    Ok(())
}

/// Whether the window in front is the game.
fn game_in_front() -> bool {
    // SAFETY: takes no arguments; returns null when no window is in front.
    let front = unsafe { GetForegroundWindow() };
    !front.is_null() && window_class(front) == GAME_CLASS
}

/// Open the clipboard, retrying briefly: another app (or the game) may hold it.
fn with_clipboard<T>(f: impl FnOnce() -> T) -> Option<T> {
    for _ in 0..10 {
        // SAFETY: a null owner is allowed; the clipboard is closed again right after `f`, on this
        // thread, which opened it.
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            let r = f();
            // SAFETY: as above.
            unsafe { CloseClipboard() };
            return Some(r);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

/// Put `text` on the clipboard as Unicode text. The clipboard is opened without an owner window, as
/// the clipboard-win crate does; Microsoft's docs warn that SetClipboardData may then fail, which
/// shows up here as an error rather than a wrong clipboard.
fn write_clipboard(text: &str) -> Result<()> {
    let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let written = with_clipboard(|| {
        // SAFETY: the clipboard is open (`with_clipboard`). The memory is allocated for exactly
        // `units`, locked before the copy and unlocked after it; SetClipboardData takes it over
        // when it succeeds, and it's freed here when it doesn't. The clipboard is emptied only once
        // the text is ready, so a failure before that leaves the player's clipboard as it was.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * size_of::<u16>());
            if memory.is_null() {
                return false;
            }
            let p = GlobalLock(memory) as *mut u16;
            if p.is_null() {
                GlobalFree(memory);
                return false;
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), p, units.len());
            GlobalUnlock(memory);
            if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT as u32, memory).is_null() {
                GlobalFree(memory);
                return false;
            }
            true
        }
    });
    if written != Some(true) {
        bail!("Couldn't put the text on the clipboard");
    }
    Ok(())
}

fn clear_clipboard() {
    // SAFETY: the clipboard is open (`with_clipboard`).
    with_clipboard(|| unsafe { EmptyClipboard() });
}

fn read_clipboard() -> Option<String> {
    // SAFETY: the clipboard is open (`with_clipboard`), so its data stays put until it's closed.
    // The handle is checked for null and locked before reading, and the text is read up to its NUL
    // terminator, which CF_UNICODETEXT data always has, then copied out before it's unlocked.
    with_clipboard(|| unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT as u32) == 0 {
            return None;
        }
        let h: HANDLE = GetClipboardData(CF_UNICODETEXT as u32);
        if h.is_null() {
            return None;
        }
        let p = GlobalLock(h) as *const u16;
        if p.is_null() {
            return None;
        }
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        GlobalUnlock(h);
        Some(s)
    })
    .flatten()
}

/// Give the game window the focus and return it, or `None` when the game isn't running.
fn focus_game_window() -> Option<GameWindow> {
    let Some(hwnd) = game_window() else {
        log::debug!("game window not found");
        return None;
    };
    // SAFETY: `hwnd` is a window handle Windows just returned; if the window has closed since, the
    // call fails rather than touching anything else.
    if unsafe { SetForegroundWindow(hwnd) } == 0 {
        log::warn!("Windows refused to bring the game to the front");
    }
    Some(GameWindow { class: GAME_CLASS.into(), title: window_title(hwnd) })
}

/// The game's window: the one in front when it's the game (with both games open, that's the one
/// being played), otherwise the first one Windows finds.
fn game_window() -> Option<HWND> {
    // SAFETY: takes no arguments; returns null when no window is in front.
    let front = unsafe { GetForegroundWindow() };
    if !front.is_null() && window_class(front) == GAME_CLASS {
        return Some(front);
    }
    let class = wide(GAME_CLASS);
    // SAFETY: `class` is a NUL-terminated UTF-16 string that outlives the call; a null window name
    // matches any title.
    let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
    (!hwnd.is_null()).then_some(hwnd)
}

/// A window's title: "Path of Exile" or "Path of Exile 2" for the game, which tells the two apart
/// (they share the window class).
fn window_title(hwnd: HWND) -> String {
    // SAFETY: `hwnd` came from Windows, and GetWindowTextW writes at most `len` UTF-16 units into
    // `buf`, its NUL included.
    utf16_text(|buf, len| unsafe { GetWindowTextW(hwnd, buf, len) })
}

fn window_class(hwnd: HWND) -> String {
    // SAFETY: as in `window_title`, for GetClassNameW.
    utf16_text(|buf, len| unsafe { GetClassNameW(hwnd, buf, len) })
}

/// Text a Win32 call copies into a caller's buffer, given the buffer and its length, returning how
/// many units it wrote before the NUL (0 on failure).
fn utf16_text(copy: impl FnOnce(*mut u16, i32) -> i32) -> String {
    let mut buf = [0u16; 256];
    let written = copy(buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..usize::try_from(written).unwrap_or(0)])
}

// ── Tray (QSystemTrayIcon in cpp/main.cpp) ───────────────────────────────────

/// Newer version for the tray menu, read by `lootingglass_tray_update` when the menu opens.
static TRAY_UPDATE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Copies the newer version (NUL-terminated UTF-8) into `buf`; returns 0 when there is none.
#[unsafe(no_mangle)]
extern "C" fn lootingglass_tray_update(buf: *mut u8, len: usize) -> i32 {
    let v = TRAY_UPDATE.lock().unwrap();
    let Some(v) = v.as_deref() else { return 0 };
    if buf.is_null() || v.len() + 1 > len {
        return 0;
    }
    // SAFETY: the caller passes a writable buffer of `len` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(v.as_ptr(), buf, v.len());
        *buf.add(v.len()) = 0;
    }
    1
}

/// Tray actions by their number in cpp/main.cpp's `TrayAction`.
static TRAY_ACTIONS: [(i32, Event); 8] = [
    (0, Event::OpenManual),
    (5, Event::OpenCurrency),
    (1, Event::OpenSettings),
    (2, Event::Quit),
    (3, Event::OpenAbout),
    (4, Event::CheckUpdates),
    (10, Event::SetGame(Game::Poe1)),
    (11, Event::SetGame(Game::Poe2)),
];

/// `TrayAction::NoAction`: a message that does nothing when clicked.
const NO_TRAY_ACTION: i32 = -1;

/// The `TrayAction` number that sends `ev`, if the tray has one.
fn tray_action(ev: &Event) -> Option<i32> {
    TRAY_ACTIONS.iter().find(|(_, e)| e == ev).map(|&(n, _)| n)
}

/// The event a `TrayAction` number sends.
fn tray_event(action: i32) -> Option<&'static Event> {
    TRAY_ACTIONS.iter().find(|&&(n, _)| n == action).map(|(_, e)| e)
}

#[unsafe(no_mangle)]
extern "C" fn lootingglass_tray_action(action: i32) {
    if let Some(ev) = tray_event(action) {
        crate::send_event(ev.clone());
    }
}

/// A left click on the tray icon.
#[unsafe(no_mangle)]
extern "C" fn lootingglass_tray_clicked() {
    crate::tray_click::clicked();
}

#[unsafe(no_mangle)]
extern "C" fn lootingglass_tray_game() -> i32 {
    match Config::current().game {
        Game::Poe1 => 1,
        Game::Poe2 => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The (virtual key, let go) of each key event in `inputs`.
    fn keys(inputs: &[INPUT]) -> Vec<(u16, bool)> {
        inputs
            .iter()
            .map(|input| {
                assert_eq!(input.r#type, INPUT_KEYBOARD);
                // SAFETY: a keyboard INPUT (checked above), whose union holds a KEYBDINPUT.
                let ki = unsafe { input.Anonymous.ki };
                (ki.wVk, ki.dwFlags & KEYEVENTF_KEYUP != 0)
            })
            .collect()
    }

    #[test]
    fn a_chat_line_is_pasted_between_enter_presses_with_ctrl_held() {
        let steps = crate::chat::paste("/hideout").unwrap().steps;
        let pressed: Vec<(u16, bool)> = steps.iter().flat_map(|step| keys(&step_inputs(step))).collect();
        let chord = |vk| [(VK_CONTROL, false), (vk, false), (vk, true), (VK_CONTROL, true)];
        let expected: Vec<(u16, bool)> = [
            vec![(VK_RETURN, false), (VK_RETURN, true)],
            chord(VK_A).to_vec(),
            chord(VK_V).to_vec(),
            vec![(VK_RETURN, false), (VK_RETURN, true)],
        ]
        .concat();
        assert_eq!(pressed, expected, "the waits press nothing");
    }

    #[test]
    fn the_log_says_why_the_game_hotkeys_are_on_or_off() {
        assert_eq!(hotkeys_state(false, true), "game in front");
        assert_eq!(hotkeys_state(false, false), "game not in front");
        assert_eq!(hotkeys_state(true, true), "paused while Settings records keys", "recording keys pauses them all");
    }

    #[test]
    fn tray_actions_map_both_ways() {
        // A number or event listed twice would make one direction disagree with the other.
        for (n, ev) in &TRAY_ACTIONS {
            assert_eq!(tray_action(ev), Some(*n), "{ev:?}");
            assert_eq!(tray_event(*n), Some(ev), "{n}");
        }
        assert_eq!(tray_action(&Event::PriceCheck), None);
        assert_eq!(tray_event(NO_TRAY_ACTION), None);
    }
}

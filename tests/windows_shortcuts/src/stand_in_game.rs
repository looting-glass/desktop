//! The stand-in game: a window of the game's class and title that copies an item on Ctrl+C, as
//! the game does, and another program's window to switch to. Neither talks to anything: the item
//! is a `dev/` sample.

use crate::window::Window;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use windows_sys::Win32::Foundation::{GlobalFree, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_C, VK_CONTROL, VK_D};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, RegisterClassW, SW_SHOWNORMAL, ShowWindow,
    TranslateMessage, WM_KEYDOWN, WNDCLASSW, WNDPROC, WS_OVERLAPPEDWINDOW,
};

/// The item the game copies, as the game puts it on the clipboard: Windows line ends.
const ITEM: &str = include_str!("../../../dev/boots-poe2.txt");

/// Times the game put the item on the clipboard.
static COPIES: AtomicUsize = AtomicUsize::new(0);
/// Times Ctrl+D reached the game: the price check's keys, while Looting Glass hadn't registered them.
static PRICE_CHECK_KEYS: AtomicUsize = AtomicUsize::new(0);

/// The stand-in game's window, and another program's.
pub struct StandInWindows {
    pub game: Window,
    pub other: Window,
}

impl StandInWindows {
    /// Open both windows, on a thread of their own that runs their message loop for as long as
    /// the tests run.
    pub fn open() -> StandInWindows {
        let (opened, desktop) = mpsc::channel();
        std::thread::Builder::new()
            .name("stand-in game".into())
            .spawn(move || {
                let game = open_window("POEWindowClass", "Path of Exile 2", Some(game_window));
                let other = open_window("LootingGlassTestOther", "Another program", Some(DefWindowProcW));
                opened.send(StandInWindows { game, other }).expect("the test waits for the windows");
                run_messages();
            })
            .expect("can't start the stand-in game's thread");
        desktop.recv().expect("the stand-in game didn't open")
    }

    /// Both windows restored and the counts back at zero, for the next scenario.
    pub fn reset(&self) {
        for window in [self.game, self.other] {
            window.restore();
        }
        COPIES.store(0, Ordering::SeqCst);
        PRICE_CHECK_KEYS.store(0, Ordering::SeqCst);
    }

    /// How many times the game put the item on the clipboard since `reset`.
    pub fn copies(&self) -> usize {
        COPIES.load(Ordering::SeqCst)
    }

    /// What the game saw, for a scenario that failed.
    pub fn report(&self) -> String {
        format!(
            "In front: {:?}. The game copied the item {} times, and got Ctrl+D itself {} times (Looting Glass hadn't registered it).",
            Window::in_front(),
            self.copies(),
            PRICE_CHECK_KEYS.load(Ordering::SeqCst),
        )
    }
}

fn open_window(class: &str, title: &str, procedure: WNDPROC) -> Window {
    let class = wide(class);
    let title = wide(title);
    // SAFETY: the strings are NUL-terminated and outlive the calls; the class is registered
    // before the window is made of it, and `procedure` lives as long as the program.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let window_class = WNDCLASSW {
            lpfnWndProc: procedure,
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            ..std::mem::zeroed()
        };
        assert_ne!(RegisterClassW(&window_class), 0, "can't register the window class");
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        assert!(!hwnd.is_null(), "can't open the {title:?} window");
        ShowWindow(hwnd, SW_SHOWNORMAL);
        Window::new(hwnd)
    }
}

fn run_messages() {
    // SAFETY: `msg` is a plain struct, valid zeroed, that this thread owns and the calls only
    // read and write.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// The game window's procedure: Ctrl+C copies the item, and Ctrl+D is counted.
unsafe extern "system" fn game_window(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: takes and returns plain values; the high bit says the key is down.
    let ctrl = unsafe { GetKeyState(i32::from(VK_CONTROL)) } < 0;
    if message == WM_KEYDOWN && ctrl {
        match wparam as u16 {
            VK_C => {
                if copy_item(hwnd) {
                    COPIES.fetch_add(1, Ordering::SeqCst);
                }
                return 0;
            }
            VK_D => {
                PRICE_CHECK_KEYS.fetch_add(1, Ordering::SeqCst);
                return 0;
            }
            _ => {}
        }
    }
    // SAFETY: hands the message on as it came.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// Put the item on the clipboard as Unicode text, owned by the game's window as the game's copy
/// is. False when Windows wouldn't; a panic here, in a window procedure, would end every test.
fn copy_item(hwnd: HWND) -> bool {
    // `lines` also drops the `\r` of a checkout with Windows line ends.
    let text = wide(&ITEM.lines().collect::<Vec<_>>().join("\r\n"));
    // SAFETY: the memory is allocated for exactly `text`, locked for the copy and unlocked after
    // it; the clipboard takes it over once SetClipboardData succeeds, and it's freed here when
    // that fails. The clipboard is open between OpenClipboard and CloseClipboard, on this thread.
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, text.len() * size_of::<u16>());
        let p = GlobalLock(memory) as *mut u16;
        if p.is_null() {
            GlobalFree(memory);
            return false;
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
        GlobalUnlock(memory);
        let copied = OpenClipboard(hwnd) != 0 && {
            let set = EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT as u32, memory).is_null();
            CloseClipboard();
            set
        };
        if !copied {
            GlobalFree(memory);
        }
        copied
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

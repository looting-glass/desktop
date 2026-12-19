//! Top-level windows on the desktop, and moving them as a player does.

use crate::{input, wait};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    PostMessageW, SC_MINIMIZE, SC_RESTORE, SetForegroundWindow, WM_CLOSE, WM_SYSCOMMAND, WS_EX_TOOLWINDOW,
};

/// A top-level window. The handle is kept as a number, which every thread may share: it only
/// names the window.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Window(usize);

impl Window {
    pub fn new(hwnd: HWND) -> Window {
        Window(hwnd as usize)
    }

    pub fn hwnd(self) -> HWND {
        self.0 as HWND
    }

    /// The window in front, if there is one.
    pub fn in_front() -> Option<Window> {
        // SAFETY: takes no arguments; returns null when no window is in front.
        let hwnd = unsafe { GetForegroundWindow() };
        (!hwnd.is_null()).then(|| Window::new(hwnd))
    }

    /// The visible top-level windows of process `pid`.
    pub fn shown_by(pid: u32) -> Vec<Window> {
        let mut windows: Vec<Window> = Vec::new();
        // SAFETY: `collect` matches WNDENUMPROC, and `windows` outlives the call, which hands it
        // back to `collect` only during the call.
        unsafe { EnumWindows(Some(collect), &mut windows as *mut Vec<Window> as LPARAM) };
        windows.into_iter().filter(|w| w.process() == pid && w.is_visible()).collect()
    }

    pub fn title(self) -> String {
        let mut buf = [0u16; 256];
        // SAFETY: GetWindowTextW writes at most `buf.len()` units, its NUL included.
        let len = unsafe { GetWindowTextW(self.hwnd(), buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..usize::try_from(len).unwrap_or(0)])
    }

    pub fn is_visible(self) -> bool {
        // SAFETY: a handle Windows gave us; a closed window just reads as hidden.
        unsafe { IsWindowVisible(self.hwnd()) != 0 }
    }

    /// Whether it's a tool window, such as the overlay (`Qt::Tool`): one the taskbar doesn't list.
    pub fn is_tool_window(self) -> bool {
        // SAFETY: plain values; a closed window reads as no styles.
        let ex_style = unsafe { GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE) };
        ex_style as u32 & WS_EX_TOOLWINDOW != 0
    }

    fn process(self) -> u32 {
        let mut pid = 0;
        // SAFETY: `pid` outlives the call, which only writes it.
        unsafe { GetWindowThreadProcessId(self.hwnd(), &mut pid) };
        pid
    }

    /// Bring the window to the front, as a click on it would.
    pub fn bring_to_front(self) {
        input::nudge_mouse();
        // SAFETY: a handle Windows gave us; a closed window just fails.
        unsafe { SetForegroundWindow(self.hwnd()) };
        assert!(wait::until(|| Window::in_front() == Some(self)), "Windows didn't bring {:?} to the front", self.title());
    }

    /// Minimize the window, as its title bar's button does.
    pub fn minimize(self) {
        self.post(WM_SYSCOMMAND, SC_MINIMIZE as usize);
        assert!(wait::until(|| Window::in_front() != Some(self)), "{:?} stayed in front after minimizing", self.title());
    }

    /// Restore the window from minimized, as its taskbar button does.
    pub fn restore(self) {
        self.post(WM_SYSCOMMAND, SC_RESTORE as usize);
    }

    /// Close the window, as its ✕ does.
    pub fn close(self) {
        self.post(WM_CLOSE, 0);
        assert!(wait::until(|| !self.is_visible()), "{:?} didn't close", self.title());
    }

    fn post(self, message: u32, wparam: usize) {
        // SAFETY: plain values to a handle Windows gave us.
        assert_ne!(unsafe { PostMessageW(self.hwnd(), message, wparam, 0) }, 0, "can't post to {:?}", self.title());
    }
}

impl std::fmt::Debug for Window {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self.title())
    }
}

/// EnumWindows' callback: adds each window to the `Vec<Window>` that `windows` points to.
unsafe extern "system" fn collect(hwnd: HWND, windows: LPARAM) -> i32 {
    // SAFETY: `shown_by` passes a pointer to its own Vec, alive for the whole enumeration.
    unsafe { (*(windows as *mut Vec<Window>)).push(Window::new(hwnd)) };
    1
}

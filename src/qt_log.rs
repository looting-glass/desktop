//! Qt's own messages, QML's included, in the app's log. Without this, a Windows build sends them
//! to the debugger, where a player can't find them, and some problems are only told there: the
//! overlay's placement, the overlay not getting the keyboard, a QML error.

use std::ffi::{CStr, c_char, c_int};

// Qt's `QtMsgType` values.
const QT_DEBUG: c_int = 0;
const QT_WARNING: c_int = 1;
const QT_INFO: c_int = 4;

/// Called from Qt's message handler (cpp/main.cpp), on any thread: log Qt's `message` of type
/// `kind` (`QtMsgType`) from `category`.
///
/// # Safety
/// `category` and `message` are non-null, NUL-terminated and live through the call.
#[unsafe(no_mangle)]
unsafe extern "C" fn lootingglass_qt_log(kind: c_int, category: *const c_char, message: *const c_char) {
    // SAFETY: logToRust (cpp/main.cpp) passes "default" for a null category, and the message's
    // QByteArray::constData(), which is never null; both live until it returns.
    let (category, message) = unsafe { (CStr::from_ptr(category), CStr::from_ptr(message)) };
    log::log!(level(kind), "{}", line(&category.to_string_lossy(), &message.to_string_lossy()));
}

/// The log level for a Qt message of type `kind` (`QtMsgType`).
fn level(kind: c_int) -> log::Level {
    match kind {
        QT_DEBUG => log::Level::Debug,
        QT_INFO => log::Level::Info,
        QT_WARNING => log::Level::Warn,
        // Critical (2) and fatal (3), after which Qt ends the app.
        _ => log::Level::Error,
    }
}

/// The line for a Qt `message` from `category` ("qml", "qt.qpa.windows"). Qt's catch-all
/// "default" category says nothing, so it's left out.
fn line(category: &str, message: &str) -> String {
    match category {
        "default" => message.to_string(),
        _ => format!("{category}: {message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QT_CRITICAL: c_int = 2;
    const QT_FATAL: c_int = 3;

    #[test]
    fn each_kind_of_qt_message_gets_its_level() {
        let levels = [QT_DEBUG, QT_INFO, QT_WARNING, QT_CRITICAL, QT_FATAL].map(level);
        assert_eq!(levels, [log::Level::Debug, log::Level::Info, log::Level::Warn, log::Level::Error, log::Level::Error]);
    }

    #[test]
    fn a_message_says_its_category_unless_it_has_none() {
        assert_eq!(line("qml", "The overlay didn't get the keyboard"), "qml: The overlay didn't get the keyboard");
        assert_eq!(line("default", "overlay placed on DP-1"), "overlay placed on DP-1");
    }
}

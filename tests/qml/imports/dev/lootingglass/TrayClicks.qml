pragma Singleton
import QtQuick

// Stands in for the Rust TrayClicks model (src/tray_clicks_model.rs) in the QML tests, with its
// roles name (the window's name in the config) and title, and the windows `TrayClick` has.
ListModel {
    ListElement { name: "currency"; title: "Currency" }
    ListElement { name: "manual-check"; title: "Manual check" }
    ListElement { name: "settings"; title: "Settings" }
}

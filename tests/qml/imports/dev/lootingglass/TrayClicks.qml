pragma Singleton
import QtQuick

// Stands in for the Rust TrayClicks model (src/tray_clicks_model.rs) in the QML tests. The tests
// fill it the way the model does when it's made, with its roles: name (the window's name in the
// config) and title.
ListModel {}

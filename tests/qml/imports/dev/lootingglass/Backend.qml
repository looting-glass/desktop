pragma Singleton
import QtQuick

// Stands in for the Rust Backend (src/bridge.rs) in the QML tests, so components that read it can
// load without the app. It has only what those components read; a test sets what it needs.
QtObject {
    property bool breezeStyle: false
}

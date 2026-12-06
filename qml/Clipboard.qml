pragma ComponentBehavior: Bound
import QtQuick

// Puts text on the clipboard through an editor nobody sees: QML has no clipboard API of its own.
// The window it's in needs the keyboard focus, as it has right after a click on it.
TextEdit {
    visible: false

    function put(value) {
        text = value
        selectAll()
        copy()
    }
}

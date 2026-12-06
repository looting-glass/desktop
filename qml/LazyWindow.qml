pragma ComponentBehavior: Bound
import QtQuick

// A window created the first time it's needed and kept after that: most sessions never open it,
// so it costs nothing until then, and once it exists reopening it is instant.
Loader {
    active: false

    // The window, created on first use.
    function window() {
        active = true
        return item
    }

    // Show the window in front and give it the keyboard.
    function open() {
        const w = window()
        w.show()
        w.raise()
        w.requestActivate()
    }
}

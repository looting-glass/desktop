import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import "icons.js" as Icons

// The overlay's drag handle. Dragging it moves the overlay (OverlayDrag follows the cursor); the
// arrow keys move it too, Shift for bigger steps, for anyone who can't drag precisely.
MouseArea {
    id: handle
    // The overlay's OverlayDrag.
    required property var overlayDrag
    // Where the overlay is on its monitor now: the arrow keys step from there.
    required property point corner
    required property color accent
    required property color faintText
    // The overlay's top left corner goes to `to`, on its monitor.
    signal moved(point to)
    // An arrow key was let go: the place it stepped to can be saved. Not saved on every
    // auto-repeat.
    signal stepsDone()

    // OverlayDrag calls this on the dragged item.
    function dragTo(dx, dy) {
        const s = overlayDrag.start
        moved(Qt.point(s.x + dx, s.y + dy))
    }

    // How far an arrow key moves the overlay, or null for other keys.
    function arrowStep(e) {
        const step = e.modifiers & Qt.ShiftModifier ? 50 : 10
        switch (e.key) {
        case Qt.Key_Left: return Qt.point(-step, 0)
        case Qt.Key_Right: return Qt.point(step, 0)
        case Qt.Key_Up: return Qt.point(0, -step)
        case Qt.Key_Down: return Qt.point(0, step)
        }
        return null
    }

    cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
    hoverEnabled: true
    // As for the resize edges: the card's scrolling would take over the drag.
    preventStealing: true
    activeFocusOnTab: true
    Accessible.role: Accessible.Grip
    Accessible.name: "Move the overlay"
    Accessible.description: "Drag, or use the arrow keys"
    onPressed: (m) => {
        forceActiveFocus()
        overlayDrag.begin(this, m)
    }
    onPositionChanged: (m) => overlayDrag.follow(this, m)
    onReleased: overlayDrag.end(this)
    onCanceled: overlayDrag.end(this)
    Keys.onPressed: (e) => {
        const d = arrowStep(e)
        if (d === null) return
        moved(Qt.point(corner.x + d.x, corner.y + d.y))
        e.accepted = true
    }
    Keys.onReleased: (e) => {
        if (arrowStep(e) !== null && !e.isAutoRepeat) stepsDone()
    }
    IconImage {
        anchors.centerIn: parent
        source: Icons.url("drag-handle")
        sourceSize: Qt.size(16, 16)
        color: handle.containsMouse || handle.pressed || handle.activeFocus ? handle.accent : handle.faintText
    }
}

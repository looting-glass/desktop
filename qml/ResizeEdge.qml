pragma ComponentBehavior: Bound
import QtQuick

// One of the overlay's resize edges, dragged like a window's: `overlayDrag` follows the cursor,
// and the edge reports how far it has moved in the directions it resizes.
MouseArea {
    id: edge
    // The overlay's OverlayDrag.
    required property var overlayDrag
    required property color accent
    // Which ways it resizes: the side edge across, the bottom edge down, the corner both.
    property bool horizontal: false
    property bool vertical: false
    // The cursor has moved this far across, or down, since the press.
    signal widthDragged(real dx)
    signal heightDragged(real dy)
    // Double-clicked: back to fitting the content's height. The width has no such size.
    signal reset()

    // OverlayDrag calls this on the dragged item.
    function dragTo(dx, dy) {
        if (horizontal) widthDragged(dx)
        if (vertical) heightDragged(dy)
    }

    z: 20
    hoverEnabled: true
    // The card scrolls (a Flickable), which would take over a drag that goes up or down.
    preventStealing: true
    onPressed: (m) => overlayDrag.begin(this, m)
    onPositionChanged: (m) => overlayDrag.follow(this, m)
    onReleased: overlayDrag.end(this)
    onCanceled: overlayDrag.end(this)
    onDoubleClicked: if (vertical) reset()
    Rectangle {
        anchors.fill: parent
        radius: 3
        color: edge.accent
        opacity: edge.pressed ? 0.8 : edge.containsMouse ? 0.45 : 0
    }
}

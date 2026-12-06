import QtQuick
import "colors.js" as Colors

// The app's one "selected / enabled" look: a subtle tint of the accent with a solid bar on the
// left. Used for checked filter rows and the selected settings page, so state reads the same
// everywhere. Put it inside the item as a background (anchors.fill: parent).
Rectangle {
    required property color accent
    required property color bar
    property bool active: false
    property bool hovered: false

    radius: 4
    color: Colors.fade(accent, active ? 0.12 : hovered ? 0.06 : 0)

    Rectangle {
        visible: parent.active
        anchors { left: parent.left; top: parent.top; bottom: parent.bottom; margins: 4 }
        width: 3
        radius: 1.5
        color: parent.bar
    }
}

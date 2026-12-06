pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// A small outlined label beside a row's name, such as "PoE 1" for a chat command only that game
// has, or "In game" for a shortcut that works only while the game is in front.
Label {
    id: tag
    // The text and outline colour, from the window's theme.
    property color tint
    // For a tooltip that says more.
    readonly property alias hovered: hover.hovered
    font.pointSize: 8
    color: tint
    leftPadding: 5
    rightPadding: 5
    background: Rectangle { color: "transparent"; border.color: tag.tint; radius: 3 }
    HoverHandler { id: hover }
}

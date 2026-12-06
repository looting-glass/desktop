import QtQuick
import QtQuick.Controls
import "textScale.js" as TextScale

// A small outlined label beside a row's name, such as "PoE 1" for a chat command only that game
// has, or "In game" for a shortcut that works only while the game is in front.
Label {
    // The text and outline colour, from the window's theme.
    property color tint
    // For a tooltip that says more.
    readonly property alias hovered: hover.hovered
    font.pointSize: TextScale.points(8)
    color: tint
    leftPadding: 5
    rightPadding: 5
    background: Rectangle { color: "transparent"; border.color: tint; radius: 3 }
    HoverHandler { id: hover }
}

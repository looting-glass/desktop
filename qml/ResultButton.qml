pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// A button in the overlay's result area that has nothing to do until a check's results arrive (a
// link to open, a note to copy). Until then it stays enabled and on screen, dimmed, without a hover
// highlight, and a click does nothing: the Breeze style repaints a button with a new palette on
// every `enabled` or `visible` change, and each repaint leaves a picture in Qt's pixmap cache
// that's never used again: one per price check, until the cache reaches its 10 MB limit (#95).
Button {
    // The window's AppTheme, for the dimmed label and the icon set.
    required property var appTheme
    // Not `text`: the Breeze style would paint that itself, on top of a custom label.
    property string label
    // There's something to do.
    property bool ready
    // What a screen reader says while there's nothing to do yet.
    property string notReadyDescription
    // A click while `ready`.
    signal triggered()
    readonly property color labelColor: ready ? palette.buttonText : appTheme.secondaryText
    focusPolicy: Qt.NoFocus
    hoverEnabled: ready
    Accessible.description: ready ? "" : notReadyDescription
    // The Breeze style doesn't pad a custom contentItem; add normal button padding.
    leftPadding: 12
    rightPadding: 12
    onClicked: if (ready) triggered()
}

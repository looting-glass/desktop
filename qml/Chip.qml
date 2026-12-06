import QtQuick
import QtQuick.Controls
import "textScale.js" as TextScale

// A fact about the checked item or map at the top of the overlay, such as "Item Level: 82" or
// "Corrupted": bold, in an outline. Unlike a Tag beside a name, it stands on its own, so it's
// bigger, and its outline can stand out (the accent) while its text doesn't.
Label {
    id: chip
    // The window's AppTheme, for the warning and faded colours.
    required property var appTheme
    // Outlined in the accent colour, such as the filter count.
    property bool accent: false
    // In the warning colour, such as "Corrupted".
    property bool warn: false
    // Faded, for the usual case that's still worth saying ("Not corrupted").
    property bool muted: false
    font.bold: true
    font.pointSize: TextScale.points(8)
    color: warn ? appTheme.danger : muted ? appTheme.secondaryText : palette.windowText
    leftPadding: 7
    rightPadding: 7
    topPadding: 3
    bottomPadding: 3
    background: Rectangle {
        radius: 4
        color: "transparent"
        border.color: chip.warn ? chip.appTheme.danger : chip.accent ? chip.palette.highlight : chip.palette.mid
    }
}

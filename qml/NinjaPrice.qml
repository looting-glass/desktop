import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// poe.ninja's price for a stackable item, and how it has moved over the last week. Hidden while
// there's none.
Control {
    id: box
    // The window's AppTheme, for the faded and signal colours.
    required property var appTheme
    // Such as "≈ 1.00 divine · 182 chaos".
    property string price
    // Such as "▲ 2% (7d) · stack of 3: …"; "▼" in front for a fall.
    property string detail
    visible: price !== ""
    leftPadding: 8
    rightPadding: 8
    topPadding: 6
    bottomPadding: 6
    background: Rectangle {
        radius: 6
        color: Colors.fade(box.palette.highlight, 0.18)
        border.color: box.palette.highlight
    }
    contentItem: ColumnLayout {
        spacing: 2
        RowLayout {
            Label { text: "poe.ninja"; font.pointSize: TextScale.points(8); font.bold: true; color: box.appTheme.secondaryText }
            Label { text: box.price; font.pointSize: TextScale.points(12); font.bold: true; Layout.fillWidth: true; elide: Text.ElideRight }
        }
        Label {
            text: box.detail
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            color: box.detail.startsWith("▼") ? box.appTheme.danger : box.appTheme.positive
        }
    }
}

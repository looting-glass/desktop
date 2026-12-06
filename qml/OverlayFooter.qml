import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts
import "textScale.js" as TextScale

// The overlay's last line: a warning when the trade site's rate limit is close, and the version,
// which makes "which version is this?" answerable from any screenshot, with a newer release
// next to it.
RowLayout {
    id: footer
    // The window's AppTheme, for the caution and faded colours.
    required property var appTheme
    // Close to the rate limit: says so before checks start waiting; empty otherwise.
    property string rateWarning
    property string version
    // A newer release, or empty.
    property string updateVersion
    // The newer release was clicked: Settings → About tells more.
    signal updateClicked()
    spacing: 0

    // Pill in the caution colour (the map check's "annoying"); text in the normal text colour so
    // it stays readable in light mode too.
    Rectangle {
        visible: footer.rateWarning !== ""
        radius: height / 2
        color: Qt.rgba(footer.appTheme.caution.r, footer.appTheme.caution.g, footer.appTheme.caution.b, 0.18)
        border.color: footer.appTheme.caution
        implicitHeight: warnRow.implicitHeight + 4
        implicitWidth: warnRow.implicitWidth + 16
        Layout.maximumWidth: implicitWidth
        Layout.fillWidth: true
        Layout.rightMargin: 8
        RowLayout {
            id: warnRow
            spacing: 4
            anchors { fill: parent; leftMargin: 8; rightMargin: 8 }
            IconImage {
                source: "qrc:/lootingglass/icons/warning.svg"
                // The smallest size its "!" still reads at.
                sourceSize: Qt.size(13, 13)
                color: footer.appTheme.caution
            }
            Label {
                text: footer.rateWarning
                font.bold: true
                font.pointSize: TextScale.points(8.5)
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }
    }
    Item { visible: footer.rateWarning === ""; Layout.fillWidth: true }
    Label {
        text: "Looting Glass " + footer.version
        font.pointSize: TextScale.points(8.5)
        color: footer.appTheme.faintText
    }
    Label {
        objectName: "updateLink"
        visible: footer.updateVersion !== ""
        text: " · " + footer.updateVersion + " available"
        font.pointSize: TextScale.points(8.5)
        font.underline: updateHover.hovered
        color: footer.palette.highlight
        HoverHandler { id: updateHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: footer.updateClicked() }
    }
}

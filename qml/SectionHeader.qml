import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts
import "textScale.js" as TextScale

// A group's heading with a rule, so the groups of a long list don't blur together (the overlay's
// filters, Settings → Shortcuts). Clicking anywhere on it folds the group away.
Control {
    id: header
    // The window's AppTheme, for the faded text colours.
    required property var appTheme
    property string title
    // Shown at the end of the rule, such as "2 of 6" ticked filters.
    property string detail
    property bool folded
    signal toggled()

    contentItem: RowLayout {
        spacing: 6
        // Disclosure chevron: › folded, ⌄ unfolded, centred in its square.
        Item {
            implicitWidth: 22
            implicitHeight: 22
            Rectangle {
                anchors.fill: parent
                radius: 4
                color: header.palette.windowText
                opacity: mouse.containsMouse ? 0.12 : 0
            }
            IconImage {
                anchors.centerIn: parent
                sourceSize: Qt.size(16, 16)
                color: header.palette.windowText
                source: header.folded ? "image://bundled/qml/icons/chevron-right.svg"
                                      : "image://bundled/qml/icons/chevron-down.svg"
            }
        }
        Label {
            text: header.title
            font.pointSize: TextScale.points(8)
            font.bold: true
            font.capitalization: Font.AllUppercase
            color: header.appTheme.secondaryText
        }
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 1
            color: header.palette.windowText
            opacity: 0.2
        }
        Label {
            visible: text !== ""
            text: header.detail
            font.pointSize: TextScale.points(8)
            color: header.appTheme.faintText
        }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: header.toggled()
        ToolTip.visible: containsMouse
        ToolTip.delay: 500
        ToolTip.text: (header.folded ? "Show " : "Hide ") + header.title.toLowerCase()
    }
}

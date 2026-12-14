// Bound: the delegates read the component's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "colors.js" as Colors
import "textScale.js" as TextScale

// A PoE 2 item's augment sockets in the item pane (`Sockets::Augment` in
// src/trade/listed_item/sockets.rs): each with what's in it, the rune, soul core or talisman's art
// and name, or an empty ring.
Flow {
    id: view
    // The window's AppTheme, for the faded colours.
    required property var appTheme
    // Each socket's augment, its name and art; the name is empty while the socket is.
    required property var slots

    spacing: 8

    Repeater {
        model: view.slots
        delegate: Rectangle {
            id: slot
            required property var modelData
            readonly property bool filled: modelData.name !== ""
            implicitWidth: slotRow.implicitWidth + 12
            implicitHeight: slotRow.implicitHeight + 8
            radius: height / 2
            color: Colors.fade(view.palette.windowText, 0.06)
            Row {
                id: slotRow
                anchors.centerIn: parent
                spacing: 6
                // The socket's ring, with the augment's art in it.
                Rectangle {
                    implicitWidth: TextScale.pixels(24)
                    implicitHeight: implicitWidth
                    radius: width / 2
                    color: Colors.fade(view.palette.windowText, 0.08)
                    border.color: Colors.fade(view.palette.windowText, 0.35)
                    border.width: 1.5
                    ItemIcon {
                        anchors.centerIn: parent
                        visible: slot.filled
                        url: slot.modelData.icon
                        size: parent.width - 4
                    }
                }
                Label {
                    objectName: "augment"
                    anchors.verticalCenter: parent.verticalCenter
                    text: slot.filled ? slot.modelData.name : "Empty"
                    color: slot.filled ? view.palette.windowText : view.appTheme.faintText
                }
            }
        }
    }
}

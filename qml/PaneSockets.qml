// Bound: the delegates read the component's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// A listed item's sockets in the item pane, drawn as its game has them (`Sockets` in
// src/trade/listed_item/sockets.rs). PoE 1: a dot per socket with its colour's letter, joined by a
// bar where linked, so a 6-link reads at a glance. PoE 2: each augment socket with what's in it,
// the rune, soul core or talisman's art and name, or an empty ring.
Item {
    id: view
    // The window's AppTheme, for the faded colours.
    required property var appTheme
    // The sockets as JSON parsed: { kind: "none" }, { kind: "linked", groups } or
    // { kind: "augment", slots }.
    required property var sockets

    // "linked", "augment", or "none".
    readonly property string kind: sockets?.kind ?? "none"
    readonly property int socketSize: TextScale.pixels(24)
    readonly property color line: Colors.fade(palette.windowText, 0.35)

    visible: kind !== "none"
    implicitWidth: kind === "augment" ? augments.implicitWidth : linked.implicitWidth
    implicitHeight: kind === "augment" ? augments.implicitHeight : linked.implicitHeight

    // A socket's ring, empty or with something in it.
    component Socket: Rectangle {
        implicitWidth: view.socketSize
        implicitHeight: view.socketSize
        radius: width / 2
        color: Colors.fade(view.palette.windowText, 0.08)
        border.color: view.line
        border.width: 1.5
    }

    // PoE 1: groups of linked sockets side by side.
    Flow {
        id: linked
        visible: view.kind === "linked"
        width: view.width
        spacing: 14
        Repeater {
            model: linked.visible ? view.sockets.groups : []
            delegate: Row {
                id: group
                required property var modelData
                Repeater {
                    model: group.modelData
                    delegate: Row {
                        id: socket
                        required property string modelData
                        required property int index
                        // The link to the socket before.
                        Rectangle {
                            visible: socket.index > 0
                            width: 8
                            height: 3
                            anchors.verticalCenter: parent.verticalCenter
                            color: view.line
                        }
                        Socket {
                            objectName: "socket"
                            Label {
                                anchors.centerIn: parent
                                text: socket.modelData
                                font.pointSize: TextScale.points(8)
                                font.bold: true
                                color: view.appTheme.secondaryText
                            }
                        }
                    }
                }
            }
        }
    }

    // PoE 2: each augment socket and what's in it.
    Flow {
        id: augments
        visible: view.kind === "augment"
        width: view.width
        spacing: 8
        Repeater {
            model: augments.visible ? view.sockets.slots : []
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
                    Socket {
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
}

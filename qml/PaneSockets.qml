// Bound: the delegates read the component's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// A listed item's sockets in the item pane, drawn as its game has them (`Sockets` in
// src/trade/listed_item/sockets.rs). PoE 1: the sockets as the game draws them on the item, in
// their colours, linked by bars, so a 6-link reads at a glance. PoE 2: each augment socket with
// what's in it, the rune, soul core or talisman's art and name, or an empty ring.
Item {
    id: view
    // The window's AppTheme, for the faded colours.
    required property var appTheme
    // The sockets as JSON parsed: { kind: "none" }, { kind: "linked", columns, sockets } or
    // { kind: "augment", slots }.
    required property var sockets

    // "linked", "augment", or "none".
    readonly property string kind: sockets?.kind ?? "none"
    readonly property int socketSize: TextScale.pixels(24)
    readonly property color line: Colors.fade(palette.windowText, 0.35)
    // Between the centres of two neighbouring PoE 1 sockets.
    readonly property int step: socketSize + TextScale.pixels(12)

    // The game's own socket and link colours: they say which gems fit, so like the item's art they
    // stay the same in every theme. The rim around each socket keeps them apart from the pane.
    readonly property var socketColours: ({
        R: { fill: "#c0392b", name: "Red socket" },
        G: { fill: "#5a9e32", name: "Green socket" },
        B: { fill: "#3f6fd1", name: "Blue socket" },
        W: { fill: "#e6e6e6", name: "White socket" },
        A: { fill: "#2b2b38", name: "Abyss socket" },
        DV: { fill: "#8a6a3b", name: "Delve socket" },
    })
    readonly property color linkColour: "#c8a060"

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

    // A PoE 1 socket's cell on the plate, by its row and column, 4 pixels in from the edge.
    component Cell: Item {
        required property var modelData
        x: 4 + modelData.column * view.step
        y: 4 + modelData.row * view.step
        width: view.step
        height: view.step
    }

    // PoE 1: the sockets on a plate the item's width, each placed by its row and column.
    Rectangle {
        id: linked
        readonly property var placed: view.kind === "linked" ? view.sockets.sockets : []
        readonly property int rows: placed.reduce((most, socket) => Math.max(most, socket.row + 1), 0)
        visible: view.kind === "linked"
        implicitWidth: (view.sockets?.columns ?? 0) * view.step + 8
        implicitHeight: rows * view.step + 8
        radius: 8
        color: Colors.fade(view.palette.windowText, 0.06)

        // The links first, so the sockets sit on top of them.
        Repeater {
            model: linked.placed
            delegate: Cell {
                id: cell
                // The link to the socket before, from this socket's centre to that one's.
                Rectangle {
                    objectName: "link"
                    visible: cell.modelData.link !== null
                    readonly property bool across: cell.modelData.link !== "up"
                    width: across ? view.step : 5
                    height: across ? 5 : view.step
                    radius: 2
                    x: cell.modelData.link === "left" ? -view.step / 2 : across ? view.step / 2 : (view.step - width) / 2
                    y: across ? (view.step - height) / 2 : -view.step / 2
                    color: view.linkColour
                }
            }
        }
        Repeater {
            model: linked.placed
            delegate: Cell {
                id: socket
                readonly property var look: view.socketColours[modelData.colour]
                    ?? { fill: view.palette.mid, name: modelData.colour + " socket" }
                Rectangle {
                    objectName: "socket"
                    // The letter, for tests and anyone who reads the colour by name.
                    readonly property string colour: socket.modelData.colour
                    anchors.centerIn: parent
                    width: view.socketSize
                    height: view.socketSize
                    radius: width / 2
                    color: socket.look.fill
                    border.color: Colors.fade(view.palette.windowText, 0.55)
                    border.width: 2
                    // A darker centre, as the game's empty sockets have.
                    Rectangle {
                        anchors.centerIn: parent
                        width: parent.width * 0.42
                        height: width
                        radius: width / 2
                        color: Qt.darker(socket.look.fill, 1.6)
                    }
                    HoverHandler { id: hover }
                    ToolTip.visible: hover.hovered
                    ToolTip.text: socket.look.name
                    Accessible.role: Accessible.StaticText
                    Accessible.name: socket.look.name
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

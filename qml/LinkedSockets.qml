// Bound: the delegates read the component's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "colors.js" as Colors
import "textScale.js" as TextScale

// A PoE 1 item's sockets in the item pane (`Sockets::Linked` in src/trade/listed_item/sockets.rs),
// as the game draws them on the item: in their colours, each at the row and column Rust placed it
// in, linked by bars, so a 6-link reads at a glance.
Rectangle {
    id: plate
    // The window's AppTheme, for the socket colours.
    required property var appTheme
    // How many sockets fit across: the item's width in inventory cells, 1 or 2.
    required property int columns
    // Each socket's colour letter, row, column and link to the socket before it ("left", "right",
    // "up", or null where they aren't linked).
    required property var sockets

    readonly property int socketSize: TextScale.pixels(24)
    // Between the centres of two neighbouring sockets.
    readonly property int step: socketSize + TextScale.pixels(12)
    readonly property int rows: sockets.reduce((most, socket) => Math.max(most, socket.row + 1), 0)
    // What each colour letter is, for the tooltip and screen readers.
    readonly property var names: ({
        R: "Red socket", G: "Green socket", B: "Blue socket", W: "White socket", A: "Abyss socket", DV: "Delve socket",
    })

    implicitWidth: columns * step + 8
    implicitHeight: rows * step + 8
    radius: 8
    color: Colors.fade(palette.windowText, 0.06)

    // A socket's cell on the plate, by its row and column, 4 pixels in from the edge.
    component Cell: Item {
        required property var modelData
        x: 4 + modelData.column * plate.step
        y: 4 + modelData.row * plate.step
        width: plate.step
        height: plate.step
    }

    // The links first, so the sockets sit on top of them.
    Repeater {
        model: plate.sockets
        delegate: Cell {
            id: cell
            // The link to the socket before, from this socket's centre to that one's.
            Rectangle {
                readonly property bool across: cell.modelData.link !== "up"
                objectName: "link"
                visible: cell.modelData.link !== null
                width: across ? plate.step : 5
                height: across ? 5 : plate.step
                radius: 2
                x: cell.modelData.link === "left" ? -plate.step / 2 : across ? plate.step / 2 : (plate.step - width) / 2
                y: across ? (plate.step - height) / 2 : -plate.step / 2
                color: plate.appTheme.linkColour
            }
        }
    }
    Repeater {
        model: plate.sockets
        delegate: Cell {
            id: socket
            readonly property color fill: plate.appTheme.socketColours[modelData.colour] ?? plate.palette.mid
            readonly property string name: plate.names[modelData.colour] ?? modelData.colour + " socket"
            Rectangle {
                // The letter, for tests and anyone who reads the colour by name.
                readonly property string colour: socket.modelData.colour
                objectName: "socket"
                anchors.centerIn: parent
                width: plate.socketSize
                height: plate.socketSize
                radius: width / 2
                color: socket.fill
                border.color: Colors.fade(plate.palette.windowText, 0.55)
                border.width: 2
                // A darker centre, as the game's empty sockets have.
                Rectangle {
                    anchors.centerIn: parent
                    width: parent.width * 0.42
                    height: width
                    radius: width / 2
                    color: Qt.darker(socket.fill, 1.6)
                }
                HoverHandler { id: hover }
                ToolTip.visible: hover.hovered
                ToolTip.text: socket.name
                Accessible.role: Accessible.StaticText
                Accessible.name: socket.name
            }
        }
    }
}

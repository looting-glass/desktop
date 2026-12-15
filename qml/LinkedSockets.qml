// Bound: the delegates read the component's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "colors.js" as Colors
import "textScale.js" as TextScale

// A PoE 1 item's sockets in the item pane (`Sockets::Linked` in src/trade/listed_item/sockets.rs),
// as the game draws them on the item: in the game's colours, which say what gems fit, each at the
// row and column Rust placed it in, linked by bars, so a 6-link reads at a glance.
Rectangle {
    id: plate
    // How many sockets fit across: the item's width in inventory cells, 1 or 2.
    required property int columns
    // Each socket's colour (its name and the game's fill), row, column and link to the socket
    // before it ("left", "right", "up", or null where they aren't linked).
    required property var sockets
    // The links' colour, the game's.
    required property color linkFill

    readonly property int socketSize: TextScale.pixels(24)
    // Between the centres of two neighbouring sockets.
    readonly property int step: socketSize + TextScale.pixels(12)
    readonly property int rows: sockets.reduce((most, socket) => Math.max(most, socket.row + 1), 0)
    // The sockets' rims, which keep them apart from any background.
    readonly property color rimColor: Colors.fade(palette.windowText, 0.55)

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
                color: plate.linkFill
            }
        }
    }
    Repeater {
        model: plate.sockets
        delegate: Cell {
            id: socket
            readonly property color fill: modelData.colour.fill
            readonly property string name: modelData.colour.name
            Rectangle {
                objectName: "socket"
                anchors.centerIn: parent
                width: plate.socketSize
                height: plate.socketSize
                radius: width / 2
                color: socket.fill
                border.color: plate.rimColor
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

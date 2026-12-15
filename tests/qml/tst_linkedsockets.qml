import QtQuick
import QtTest
import "../../qml"
import "children.js" as Children

// A PoE 1 item's sockets in the item pane: each where Rust placed it, in the game's colours Rust
// gives, linked by bars.
Item {
    width: 340
    height: 200

    LinkedSockets {
        id: plate
        columns: 2
        linkFill: "#c8a060"
        // Red-green linked across the first row, blue under green, unlinked (as `Sockets::Linked`
        // gives them).
        sockets: [
            { colour: { name: "Red socket", fill: "#c0392b" }, row: 0, column: 0, link: null },
            { colour: { name: "Green socket", fill: "#5a9e32" }, row: 0, column: 1, link: "left" },
            { colour: { name: "Blue socket", fill: "#3f6fd1" }, row: 1, column: 1, link: null },
        ]
    }

    TestCase {
        name: "LinkedSockets"
        when: windowShown

        function test_sockets_sit_where_rust_placed_them_in_their_colours() {
            const sockets = Children.named(plate, "socket")
            compare(sockets.map(socket => socket.color), [Qt.color("#c0392b"), Qt.color("#5a9e32"), Qt.color("#3f6fd1")])
            compare(sockets[2].Accessible.name, "Blue socket")
            verify(sockets[1].parent.x > sockets[0].parent.x, "G right of R")
            compare(sockets[2].parent.x, sockets[1].parent.x, "B under G")
            verify(sockets[2].parent.y > sockets[1].parent.y)
        }

        function test_only_linked_sockets_have_a_link() {
            const links = Children.named(plate, "link")
            compare(links.length, 1, "only red-green linked")
            compare(links[0].color, Qt.color("#c8a060"), "in the game's gold")
        }

        function test_the_plate_is_as_wide_and_tall_as_its_sockets() {
            compare(plate.implicitWidth, 2 * plate.step + 8, "two columns")
            compare(plate.implicitHeight, 2 * plate.step + 8, "two rows")
        }
    }
}

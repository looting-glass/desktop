import QtQuick
import QtTest
import "../../qml"

// The item pane's sockets: PoE 1's as linked dots, PoE 2's as what's in each augment socket.
Item {
    width: 340
    height: 200

    TestTheme { id: theme }

    PaneSockets {
        id: view
        width: parent.width
        appTheme: theme
        sockets: null
    }

    TestCase {
        name: "PaneSockets"
        when: windowShown

        function named(item, name) {
            let found = item.objectName === name && item.visible ? [item] : []
            for (const child of item.children)
                found = found.concat(named(child, name))
            return found
        }

        function test_nothing_without_sockets() {
            view.sockets = { kind: "none" }
            verify(!view.visible)
            view.sockets = null
            verify(!view.visible)
        }

        function test_poe1_sockets_sit_where_rust_placed_them_in_their_colours() {
            // R-G linked across the first row, B under G, unlinked (as `Sockets::Linked` gives them).
            view.sockets = { kind: "linked", columns: 2, sockets: [
                { colour: "R", row: 0, column: 0, link: null },
                { colour: "G", row: 0, column: 1, link: "left" },
                { colour: "B", row: 1, column: 1, link: null },
            ] }
            verify(view.visible)
            const sockets = named(view, "socket")
            compare(sockets.map(socket => socket.colour), ["R", "G", "B"])
            compare(sockets[0].color, view.socketColours.R.fill)
            compare(sockets[2].Accessible.name, "Blue socket")
            verify(sockets[1].parent.x > sockets[0].parent.x, "G right of R")
            compare(sockets[2].parent.x, sockets[1].parent.x, "B under G")
            verify(sockets[2].parent.y > sockets[1].parent.y)
            compare(named(view, "link").length, 1, "only R-G linked")
            compare(view.implicitHeight, 2 * view.step + 8, "two rows")
        }

        function test_poe2_sockets_show_what_is_in_them() {
            view.sockets = { kind: "augment", slots: [{ name: "Lesser Desert Rune", icon: "" }, { name: "", icon: "" }] }
            verify(view.visible)
            compare(named(view, "augment").map(label => label.text), ["Lesser Desert Rune", "Empty"])
            compare(named(view, "socket").length, 0, "no PoE 1 dots")
            compare(named(view, "augment")[1].color, theme.faintText, "an empty socket is faint")
        }
    }
}

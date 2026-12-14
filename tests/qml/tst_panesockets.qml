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

        function links(item) {
            // The bars between linked sockets: the visible 3-pixel-high rectangles.
            let found = item instanceof Rectangle && item.height === 3 && item.visible ? 1 : 0
            for (const child of item.children)
                found += links(child)
            return found
        }

        function test_nothing_without_sockets() {
            view.sockets = { kind: "none" }
            verify(!view.visible)
            view.sockets = null
            verify(!view.visible)
        }

        function test_poe1_sockets_show_their_colours_and_links() {
            view.sockets = { kind: "linked", groups: [["R", "G", "B"], ["W"]] }
            verify(view.visible)
            const sockets = named(view, "socket")
            compare(sockets.map(socket => socket.children[0].text), ["R", "G", "B", "W"])
            compare(links(view), 2, "R-G-B linked, W apart")
            tryVerify(() => view.implicitHeight > 0, 1000, "laid out")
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

import QtQuick
import QtTest
import "../../qml"
import "children.js" as Children

// A PoE 2 item's augment sockets in the item pane: what's in each, or that it's empty.
Item {
    width: 340
    height: 200

    TestTheme { id: theme }

    AugmentSockets {
        id: view
        width: parent.width
        appTheme: theme
        slots: [{ name: "Lesser Desert Rune", icon: "" }, { name: "", icon: "" }]
    }

    TestCase {
        name: "AugmentSockets"
        when: windowShown

        function test_each_socket_shows_what_is_in_it() {
            const augments = Children.named(view, "augment")
            compare(augments.map(label => label.text), ["Lesser Desert Rune", "Empty"])
            compare(augments[0].color, view.palette.windowText)
            compare(augments[1].color, theme.faintText, "an empty socket is faint")
        }
    }
}

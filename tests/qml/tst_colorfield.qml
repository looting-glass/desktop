import QtQuick
import QtTest
import "../../qml"

// A colour on Settings → Appearance: a hex code typed in, or picked with the dot or the pencil.
Item {
    width: 300
    height: 40

    ColorField {
        id: field
        label: "Accent"
        text: "#e8833a"
    }

    SignalSpy { id: edits; target: field; signalName: "edited" }
    SignalSpy { id: picks; target: field; signalName: "pick" }

    TestCase {
        name: "ColorField"
        when: windowShown

        function init() {
            field.text = "#e8833a"
            edits.clear()
            picks.clear()
        }

        function typeHex(keys) {
            const hex = findChild(field, "hex")
            mouseClick(hex)
            hex.selectAll()
            for (const key of keys) keyClick(key)
        }

        function test_a_whole_colour_is_reported_once_typed() {
            typeHex([Qt.Key_1, Qt.Key_2, Qt.Key_3, Qt.Key_A, Qt.Key_B])
            compare(edits.count, 0, "five digits aren't a colour yet")
            keyClick(Qt.Key_C)
            compare(edits.count, 1)
            verify(field.valid)
            compare(field.value, Qt.color("#123abc"))
        }

        function test_the_hash_is_optional() {
            field.text = "3fb5a8"
            verify(field.valid)
            compare(field.value, Qt.color("#3fb5a8"))
        }

        function test_only_hex_digits_go_in() {
            typeHex([Qt.Key_G, Qt.Key_Z, Qt.Key_1])
            compare(findChild(field, "hex").text, "1")
            verify(!field.valid)
        }

        function test_the_dot_and_the_pencil_open_the_picker() {
            mouseClick(findChild(field, "dot"))
            compare(picks.count, 1)
            mouseClick(findChild(field, "pencil"))
            compare(picks.count, 2)
        }
    }
}

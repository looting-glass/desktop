import QtQuick
import QtTest
import "../../qml"

// A ToggleRow with no controls inside, like the search option chips.
Item {
    width: 300
    height: 40

    ToggleRow {
        id: chip
        anchors.fill: parent
        on: false
        accent: "steelblue"
        bar: "steelblue"
        onToggled: on = !on
    }

    TestCase {
        name: "ToggleRow"
        when: windowShown

        function test_each_click_toggles() {
            mouseClick(chip)
            compare(chip.on, true, "the first click turns it on")
            mouseClick(chip)
            compare(chip.on, false, "the second turns it off again")
        }
    }
}

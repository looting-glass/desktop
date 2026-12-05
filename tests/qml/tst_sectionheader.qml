import QtQuick
import QtTest
import "../../qml"

// A group heading, as the overlay's filters and Settings → Shortcuts use it.
Item {
    width: 300
    height: 30

    // Stands in for the window's AppTheme: the header takes only its faded text colours.
    QtObject {
        id: looks
        property color secondaryText: "gray"
        property color faintText: "lightgray"
    }

    SectionHeader {
        id: header
        anchors.fill: parent
        appTheme: looks
        title: "Mods"
        detail: "1 of 5"
        onToggled: folded = !folded
    }

    TestCase {
        name: "SectionHeader"
        when: windowShown

        function init() {
            header.folded = false
        }

        function test_a_click_folds_and_the_next_unfolds() {
            mouseClick(header)
            compare(header.folded, true, "the first click folds the group")
            mouseClick(header)
            compare(header.folded, false, "the second unfolds it again")
        }

        function test_anywhere_on_it_folds() {
            mouseClick(header, 5, header.height / 2)
            compare(header.folded, true, "on the chevron")
            mouseClick(header, header.width - 5, header.height / 2)
            compare(header.folded, false, "on the count at the end of the rule")
        }
    }
}

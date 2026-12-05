import QtQuick
import QtTest
import "../../qml"

// The overlay's Copy price note button: it copies only once there's a note.
Item {
    width: 200
    height: 40

    // Stands in for the window's AppTheme: the button takes only these.
    QtObject {
        id: looks
        property color secondaryText: "gray"
        property bool desktopIcons: false
    }

    CopyButton {
        id: copy
        property var copiedTexts: []
        anchors.fill: parent
        appTheme: looks
        label: "Copy price note"
        copyText: text => copiedTexts = copiedTexts.concat([text])
    }

    TestCase {
        name: "CopyButton"
        when: windowShown

        function init() {
            copy.copiedTexts = []
            copy.copied = ""
        }

        function test_a_click_without_a_note_copies_nothing() {
            mouseClick(copy)
            compare(copy.copiedTexts, [], "nothing to copy yet")
            verify(copy.enabled, "it stays enabled, so Breeze doesn't repaint it (#95)")
            verify(!copy.hoverEnabled, "and has no hover highlight")
        }

        function test_a_click_copies_the_note() {
            copy.copied = "~price 4 exalted"
            mouseClick(copy)
            compare(copy.copiedTexts, ["~price 4 exalted"])
            verify(copy.hoverEnabled)
        }
    }
}

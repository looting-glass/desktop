import QtQuick
import QtTest
import "../../qml"

// A shortcut's keys in Settings → Shortcuts: recorded with a click on KDE, typed on Windows.
Item {
    width: 400
    height: 80

    // Stands in for the window's AppTheme.
    QtObject {
        id: looks
        property bool desktopIcons: false
        property color faintText: "lightgray"
        property color caution: "orange"
    }

    ShortcutKeys {
        id: keys
        appTheme: looks
        mode: "record"
        savedKeys: "Ctrl+D"
    }

    SignalSpy { id: combinations; target: keys; signalName: "combination" }
    SignalSpy { id: clears; target: keys; signalName: "cleared" }
    SignalSpy { id: typings; target: keys; signalName: "typed" }

    TestCase {
        name: "ShortcutKeys"
        when: windowShown

        function init() {
            keys.mode = "record"
            keys.pending = undefined
            keys.typedKeys = undefined
            combinations.clear()
            clears.clear()
            typings.clear()
        }

        function keyButton() {
            return findChild(keys, "keyButton")
        }

        function startRecording() {
            mouseClick(keyButton())
            verify(keys.recording, "a click starts recording")
        }

        function test_a_combination_is_handed_over_and_recording_stops() {
            startRecording()
            keyPress(Qt.Key_Control)
            compare(keyButton().text, "Ctrl+…", "a held modifier shows on its own")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(combinations.count, 1)
            compare(combinations.signalArguments[0][0], Qt.ControlModifier | Qt.Key_F6)
            verify(!keys.recording)
            keyRelease(Qt.Key_Control)
        }

        function test_backspace_clears_and_escape_changes_nothing() {
            startRecording()
            keyClick(Qt.Key_Escape)
            verify(!keys.recording, "Escape stops")
            compare(combinations.count + clears.count, 0, "without a change")
            startRecording()
            keyClick(Qt.Key_Backspace)
            compare(clears.count, 1)
            compare(combinations.count, 0)
        }

        function test_unsaved_keys_show_with_a_dot() {
            keys.pending = { keys: "F5", conflict: "" }
            compare(keyButton().text, "F5 •")
            keys.pending = { keys: "Ctrl+D", conflict: "" }
            compare(keyButton().text, "Ctrl+D", "picking the saved keys again is no change")
        }

        function test_typed_keys_are_handed_over() {
            keys.mode = "type"
            const field = findChild(keys, "typedField")
            mouseClick(field)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Backspace)
            keyClick(Qt.Key_F)
            compare(typings.count, 2)
            compare(typings.signalArguments[1][0], "Ctrl+f")
        }
    }
}

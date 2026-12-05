import QtQuick
import QtTest
import "../../qml"

// The shortcut keys changed in Settings and not saved yet, and a shortcut's keys shown through
// them (BoundKeys).
Item {
    width: 400
    height: 80

    ShortcutEdits { id: edits; mode: "record" }

    BoundKeys {
        id: bound
        appTheme: TestTheme {}
        edits: edits
        shortcutId: "price-check"
        savedKeys: "Ctrl+D"
    }

    SignalSpy { id: checks; target: edits; signalName: "checkRequested" }
    SignalSpy { id: recordings; target: edits; signalName: "recordingToggled" }

    TestCase {
        name: "ShortcutEdits"
        when: windowShown

        function init() {
            edits.mode = "record"
            edits.discardRecorded()
            edits.discardTyped()
            checks.clear()
            recordings.clear()
        }

        function test_staged_keys_show_and_are_bound_on_save() {
            edits.stage("price-check", Qt.Key_F5, "F5", "Spectacle")
            compare(bound.keys, "F5")
            compare(edits.recordedKeys(), { "price-check": Qt.Key_F5 })
            edits.discardRecorded()
            compare(bound.keys, "Ctrl+D", "Close goes back to the saved keys")
        }

        function test_a_recorded_combination_is_checked_first() {
            mouseClick(findChild(bound, "keyButton"))
            compare(recordings.signalArguments[0][0], true, "shortcuts pause while recording")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(checks.count, 1)
            compare(checks.signalArguments[0][0], "price-check")
            compare(checks.signalArguments[0][1], Qt.ControlModifier | Qt.Key_F6)
            compare(bound.keys, "Ctrl+D", "nothing staged until the check answers")
            compare(recordings.signalArguments[recordings.count - 1][0], false)
        }

        function test_clearing_stages_no_keys() {
            mouseClick(findChild(bound, "keyButton"))
            keyClick(Qt.Key_Backspace)
            compare(bound.keys, "")
            compare(edits.recordedKeys(), { "price-check": 0 })
        }

        function test_typed_keys_wait_for_save() {
            edits.mode = "type"
            const field = findChild(bound, "typedField")
            mouseClick(field)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Backspace)
            keyClick(Qt.Key_E)
            compare(edits.typed["price-check"], "Ctrl+e")
            edits.discardTyped()
            compare(field.text, "Ctrl+D")
        }
    }
}

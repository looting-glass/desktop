import QtQuick
import QtTest
import "../../qml"

// The overlay's top row: its buttons report clicks, and the drag handle moves the overlay with a
// drag or the arrow keys.
Item {
    width: 380
    height: 40

    // Stands in for OverlayDrag: begin and end are recorded, and follow drags the handle by how
    // far the mouse has moved since the press.
    QtObject {
        id: fakeDrag
        property rect start: Qt.rect(100, 50, 380, 600)
        property point press
        property var calls: []
        function begin(area, mouse) { press = Qt.point(mouse.x, mouse.y); calls = calls.concat(["begin"]) }
        function follow(area, mouse) { area.dragTo(mouse.x - press.x, mouse.y - press.y) }
        function end(area) { calls = calls.concat(["end"]) }
    }

    OverlayHeader {
        id: header
        width: parent.width
        appTheme: TestTheme {}
        overlayDrag: fakeDrag
        corner: Qt.point(1500, 80)
        title: "Boots"
    }

    SignalSpy { id: moves; target: header; signalName: "moved" }
    SignalSpy { id: stepsDone; target: header; signalName: "stepsDone" }
    SignalSpy { id: settings; target: header; signalName: "settingsClicked" }
    SignalSpy { id: pins; target: header; signalName: "pinToggled" }
    SignalSpy { id: closes; target: header; signalName: "closeClicked" }

    TestCase {
        name: "OverlayHeader"
        when: windowShown

        function init() {
            header.pinned = false
            fakeDrag.calls = []
            for (const spy of [moves, stepsDone, settings, pins, closes]) spy.clear()
        }

        function lastMove() {
            const to = moves.signalArguments[moves.count - 1][0]
            return [to.x, to.y]
        }

        function test_buttons_report_their_clicks() {
            mouseClick(findChild(header, "settingsButton"))
            compare(settings.count, 1)
            mouseClick(findChild(header, "closeButton"))
            compare(closes.count, 1)
        }

        function test_the_pin_reports_the_new_state() {
            mouseClick(findChild(header, "pinButton"))
            compare(pins.count, 1)
            compare(pins.signalArguments[0][0], true)
        }

        function test_dragging_the_handle_moves_from_where_the_drag_started() {
            const handle = header.handle
            mousePress(handle, 5, 5)
            mouseMove(handle, 25, 15)
            mouseRelease(handle, 25, 15)
            compare(fakeDrag.calls, ["begin", "end"])
            compare(lastMove(), [120, 60], "the drag's start plus the 20, 10 the mouse moved")
            verify(handle.activeFocus, "so the arrow keys move it next")
        }

        function test_arrow_keys_step_from_where_the_overlay_is() {
            header.handle.forceActiveFocus()
            keyClick(Qt.Key_Left)
            compare(lastMove(), [1490, 80])
            keyClick(Qt.Key_Down, Qt.ShiftModifier)
            compare(lastMove(), [1500, 130], "Shift takes bigger steps")
            compare(stepsDone.count, 2, "each let-go key saves the place")
            keyClick(Qt.Key_A)
            compare(moves.count, 2, "other keys don't move it")
            compare(stepsDone.count, 2)
        }
    }
}

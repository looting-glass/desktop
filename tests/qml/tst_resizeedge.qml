import QtQuick
import QtTest
import "../../qml"

// The overlay's resize edges: a drag reports how far the cursor moved in the directions the edge
// resizes, and a double-click on an edge that sets the height goes back to fitting the content.
Item {
    width: 200
    height: 200

    // Stands in for OverlayDrag, dragging the edge by how far the mouse moved since the press.
    QtObject {
        id: fakeDrag
        property point press
        function begin(area, mouse) { press = Qt.point(mouse.x, mouse.y) }
        function follow(area, mouse) { area.dragTo(mouse.x - press.x, mouse.y - press.y) }
        function end(area) {}
    }

    ResizeEdge { id: side; horizontal: true; overlayDrag: fakeDrag; accent: "steelblue"; width: 6; height: 200 }
    ResizeEdge { id: bottom; vertical: true; overlayDrag: fakeDrag; accent: "steelblue"; y: 194; width: 200; height: 6 }
    ResizeEdge { id: corner; horizontal: true; vertical: true; overlayDrag: fakeDrag; accent: "steelblue"; x: 184; y: 184; width: 16; height: 16 }

    SignalSpy { id: sideWidths; target: side; signalName: "widthDragged" }
    SignalSpy { id: sideHeights; target: side; signalName: "heightDragged" }
    SignalSpy { id: cornerWidths; target: corner; signalName: "widthDragged" }
    SignalSpy { id: cornerHeights; target: corner; signalName: "heightDragged" }
    SignalSpy { id: sideResets; target: side; signalName: "reset" }
    SignalSpy { id: bottomResets; target: bottom; signalName: "reset" }

    TestCase {
        name: "ResizeEdge"
        when: windowShown

        function init() {
            for (const spy of [sideWidths, sideHeights, cornerWidths, cornerHeights, sideResets, bottomResets]) spy.clear()
        }

        function test_a_side_drag_reports_the_width_only() {
            mousePress(side, 3, 100)
            mouseMove(side, -37, 110)
            mouseRelease(side, -37, 110)
            compare(sideWidths.count, 1)
            compare(sideWidths.signalArguments[0][0], -40, "from the press")
            compare(sideHeights.count, 0, "the height stays as it is")
        }

        function test_a_corner_drag_reports_both() {
            mousePress(corner, 8, 8)
            mouseMove(corner, 28, 38)
            mouseRelease(corner, 28, 38)
            compare(cornerWidths.signalArguments[0][0], 20)
            compare(cornerHeights.signalArguments[0][0], 30)
        }

        function test_double_click_resets_only_the_height() {
            mouseDoubleClickSequence(bottom, 100, 3)
            compare(bottomResets.count, 1)
            mouseDoubleClickSequence(side, 3, 100)
            compare(sideResets.count, 0, "the width has no size to go back to")
        }
    }
}

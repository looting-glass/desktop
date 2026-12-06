import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"

// A drag of the overlay's handle or a resize edge: the dragged item hears how far the cursor has
// moved since the press, a click is no drag, and a drag that ends is saved.
Item {
    id: root
    width: 400
    height: 300

    // The parts of the overlay window OverlayDrag reads.
    Window {
        id: overlay
        property int cardX: 100
        property int cardY: 50
        property int overlayWidth: 380
        property int overlayHeight: 600
        property bool coversMonitor: true
    }

    // Records each dragTo, as the handle and the edges act on it.
    component Draggable: Rectangle {
        property var moves: []
        width: 40
        height: 40
        function dragTo(dx, dy) { moves = moves.concat([[dx, dy]]) }
    }
    Draggable { id: handle }
    Draggable { id: edge; x: 200 }

    OverlayDrag { id: drag; window: overlay; handle: handle }

    TestCase {
        name: "OverlayDrag"
        when: windowShown

        function init() {
            handle.moves = []
            edge.moves = []
            Backend.overlaySaves = 0
            Backend.placed = []
        }

        function test_the_monitor_is_the_windows() {
            compare(drag.monitor.name, overlay.screen.name)
        }

        function test_a_drag_follows_the_cursor_from_the_press() {
            drag.begin(handle, { x: 10, y: 10 })
            compare(drag.start, Qt.rect(100, 50, 380, 600), "where the overlay was")
            drag.follow(handle, { x: 40, y: 30 })
            drag.follow(handle, { x: 60, y: 10 })
            compare(handle.moves, [[30, 20], [50, 0]])
            drag.end(handle)
            compare(Backend.overlaySaves, 1, "the new place is saved once")
            compare(Backend.placed, [], "and stays on this monitor")
        }

        function test_a_click_is_no_drag() {
            drag.begin(edge, { x: 5, y: 5 })
            drag.follow(edge, { x: 6, y: 6 })
            drag.end(edge)
            compare(edge.moves, [], "within the start-drag distance")
            compare(Backend.overlaySaves, 0, "nothing to save")
        }

        function test_only_the_pressed_item_is_dragged() {
            drag.begin(edge, { x: 5, y: 5 })
            drag.follow(handle, { x: 80, y: 80 })
            compare(handle.moves, [])
            compare(edge.moves, [])
            drag.end(handle)
            compare(Backend.overlaySaves, 0, "the other item's end doesn't end this drag")
            drag.end(edge)
        }
    }
}

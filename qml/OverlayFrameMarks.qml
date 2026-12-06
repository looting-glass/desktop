pragma ComponentBehavior: Bound
import QtQuick
import dev.lootingglass

// LOOTINGGLASS_MEASURE: tells the measuring run (`measure.rs`) when the overlay draws its first
// frame after it opens ("shown"), its first frame with the result ("result"), and when it's
// hidden. The overlay's own FirstFrameMark. (The handlers use the properties unqualified: an id
// lookup of this object from its own handlers crashes Qt's compiled QML.)
Connections {
    required property Window window
    property bool shown: false
    property bool result: false

    target: Backend.measuring ? window : null
    function onVisibleChanged() {
        if (window.visible) {
            shown = false
            result = false
        } else {
            Backend.measureMark("hidden")
        }
    }
    function onFrameSwapped() {
        if (!window.visible) return
        if (!shown) {
            shown = true
            Backend.measureMark("shown")
        }
        if (!result && Backend.overlayState === "result") {
            result = true
            Backend.measureMark("result")
        }
    }
}

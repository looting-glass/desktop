pragma ComponentBehavior: Bound
import QtQuick
import dev.lootingglass

// LOOTINGGLASS_MEASURE: tells the measuring run (`measure.rs`) when `window` draws its first frame
// after it opens, as `mark`. (The handlers use the properties unqualified: an id lookup of this
// object from its own handlers crashes Qt's compiled QML.)
Connections {
    required property Window window
    required property string mark
    property bool reported: false

    target: Backend.measuring ? window : null
    function onVisibleChanged() {
        if (window.visible) reported = false
    }
    function onFrameSwapped() {
        if (window.visible && !reported) {
            reported = true
            Backend.measureMark(mark)
        }
    }
}

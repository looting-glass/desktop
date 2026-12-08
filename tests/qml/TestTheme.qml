import QtQuick

// Stands in for a window's AppTheme (qml/AppTheme.qml) in the tests, with no Backend to read the
// theme from: keep its properties in step with AppTheme's.
QtObject {
    property bool desktopIcons: false
    property var iconTint: "black"
    property color secondaryText: "gray"
    property color faintText: "lightgray"
    property color selectionBar: "steelblue"
    property color danger: "red"
    property color caution: "orange"
    property color positive: "green"

    function iconSource(path) {
        return desktopIcons ? Qt.resolvedUrl("../../" + path) : "image://bundled/" + path
    }
}

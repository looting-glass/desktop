import QtQuick
import QtQuick.Layouts
import "textScale.js" as TextScale

// Two-column settings form (right-aligned labels, controls on the right), centred at the top
// of its page. Put a FormLabel before each control; full-width rows use Layout.columnSpan: 2.
Item {
    default property alias content: grid.data
    // For the boxes and fields that hold a name or a choice, so they line up.
    readonly property int fieldWidth: TextScale.pixels(260)
    GridLayout {
        id: grid
        anchors.top: parent.top
        anchors.topMargin: 8
        anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(implicitWidth, parent.width)
        columns: 2
        columnSpacing: 12
        rowSpacing: 8
    }
}

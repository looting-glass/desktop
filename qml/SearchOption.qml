import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts

// A whole-search option (base type, corrupted), toggled like the filter rows below it. Drawn as a
// chip, outlined so it reads as something to click, with a mark before its text: a check when an
// on/off option is on, circling arrows on one that steps through states. In a layout it's as wide
// as its text, which is cut short when there's less room.
ToggleRow {
    id: option
    property alias text: optionLabel.text
    // Steps through more than two states, like Corrupted: any, no, yes.
    property bool cycles: false
    required property color faintText
    label: text
    implicitWidth: chip.implicitWidth + 16
    implicitHeight: chip.implicitHeight + 10
    Layout.fillWidth: true
    Layout.maximumWidth: Math.ceil(implicitWidth)
    Rectangle {
        anchors.fill: parent
        radius: 4
        color: "transparent"
        border.width: 1
        border.color: option.on ? option.accent : option.faintText
    }
    RowLayout {
        id: chip
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter
                  leftMargin: 10; rightMargin: 6 }
        spacing: 6
        IconImage {
            // A check only when on: a faint one would still read as checked.
            visible: option.cycles || option.on
            source: option.cycles ? "image://bundled/qml/icons/refresh.svg"
                                  : "image://bundled/qml/icons/check.svg"
            sourceSize: Qt.size(12, 12)
            color: option.on ? option.accent : option.faintText
        }
        Label { id: optionLabel; elide: Text.ElideRight; Layout.fillWidth: true }
    }
}

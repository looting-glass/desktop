import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl

// A whole-search option (base type, corrupted), toggled like the filter rows below it. Drawn as a
// chip, outlined so it reads as something to click, with a mark before its text: a check when an
// on/off option is on, circling arrows on one that steps through states.
ToggleRow {
    id: option
    property alias text: optionLabel.text
    // Steps through more than two states, like Corrupted: any, no, yes.
    property bool cycles: false
    required property color faintText
    label: text
    implicitWidth: chip.implicitWidth + 16
    implicitHeight: chip.implicitHeight + 10
    Rectangle {
        anchors.fill: parent
        radius: 4
        color: "transparent"
        border.width: 1
        border.color: option.on ? option.accent : option.faintText
    }
    Row {
        id: chip
        x: 10
        anchors.verticalCenter: parent.verticalCenter
        spacing: 6
        IconImage {
            // A check only when on: a faint one would still read as checked.
            visible: option.cycles || option.on
            anchors.verticalCenter: parent.verticalCenter
            source: option.cycles ? "image://bundled/qml/icons/refresh.svg"
                                  : "image://bundled/qml/icons/check.svg"
            sourceSize: Qt.size(12, 12)
            color: option.on ? option.accent : option.faintText
        }
        Label { id: optionLabel; anchors.verticalCenter: parent.verticalCenter }
    }
}

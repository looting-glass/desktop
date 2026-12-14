import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts

// A whole-search option (base type, corrupted, rarity), toggled like the filter rows below it. Drawn as a
// chip, outlined so it reads as something to click, with a mark before its text: a check when an
// on/off option is on, circling arrows on one that steps through states, a chevron on one that
// opens a list. Its text is cut short when there's no room for all of it.
ToggleRow {
    id: option

    enum Mark {
        Check, // on or off, like Base
        Cycle, // steps through more than two states, like Corrupted: any, no, yes
        List // opens a list to pick from, like Rarity
    }

    property alias text: optionLabel.text
    property int mark: SearchOption.Mark.Check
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
    RowLayout {
        id: chip
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter
                  leftMargin: 10; rightMargin: 6 }
        spacing: 6
        IconImage {
            // A check only when on: a faint one would still read as checked.
            visible: option.mark !== SearchOption.Mark.Check || option.on
            source: {
                switch (option.mark) {
                case SearchOption.Mark.Cycle: return "image://bundled/qml/icons/refresh.svg"
                case SearchOption.Mark.List: return "image://bundled/qml/icons/chevron-down.svg"
                default: return "image://bundled/qml/icons/check.svg"
                }
            }
            sourceSize: Qt.size(12, 12)
            color: option.on ? option.accent : option.faintText
        }
        Label { id: optionLabel; elide: Text.ElideRight; Layout.fillWidth: true }
    }
}

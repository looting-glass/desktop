import QtQuick

// A search filter or option that's switched by clicking anywhere on it, with no checkbox: the
// AccentTint shows it's on, and a lighter tint on hover shows it can be clicked. Put the content
// inside it; controls in there, like the min/max fields, keep their own clicks.
Item {
    id: row
    required property bool on
    required property color accent
    required property color bar
    // What screen readers announce, as they would a checkbox's text.
    property string label
    signal toggled()

    Accessible.role: Accessible.CheckBox
    Accessible.name: label
    Accessible.checkable: true
    Accessible.checked: on
    Accessible.onToggleAction: toggled()

    AccentTint { anchors.fill: parent; accent: row.accent; bar: row.bar; active: row.on; hovered: hover.hovered }
    // Declared before the content, so controls in the content are on top and take their clicks.
    MouseArea {
        anchors.fill: parent
        onClicked: {
            // Take focus first, so a min or max still being typed in this row is applied (and
            // turns the row on) before the click turns it off, not after.
            row.forceActiveFocus()
            row.toggled()
        }
    }
    // A handler rather than the MouseArea's own hover, so the row stays lit while the pointer is
    // over one of its controls.
    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }
}

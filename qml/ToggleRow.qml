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
    // The pointer is over the row or one of its controls, for a tooltip.
    readonly property alias hovered: hover.hovered
    signal toggled()

    // Whether one of the row's controls has the keyboard focus. Not the row itself: it takes the
    // focus on every click, so counting it would make the next click look like an edit.
    function controlHasFocus() {
        for (let item = Window.activeFocusItem?.parent; item; item = item.parent)
            if (item === row) return true
        return false
    }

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
            // A click while a min or max in this row is being typed applies it (taking the focus
            // ends the edit, and a new bound turns the row on) and does nothing more: toggling
            // as well would switch off the row the new bound is for.
            const typing = row.controlHasFocus()
            row.forceActiveFocus()
            if (!typing) row.toggled()
        }
    }
    // A handler rather than the MouseArea's own hover, so the row stays lit while the pointer is
    // over one of its controls.
    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }
}

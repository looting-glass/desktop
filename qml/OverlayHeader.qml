import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The overlay's top row: the drag handle, what's being checked, and the Settings, pin and close
// buttons.
RowLayout {
    id: header
    // The window's AppTheme, for the icon set and the faded colours.
    required property var appTheme
    // The overlay's OverlayDrag, and where the overlay is on its monitor (MoveHandle).
    required property var overlayDrag
    required property point corner
    property string title
    // Pinned: only Esc or ✕ closes the overlay.
    property bool pinned
    readonly property alias handle: mover
    signal moved(point to)
    signal stepsDone()
    signal settingsClicked()
    signal pinToggled(bool pinned)
    signal closeClicked()

    MoveHandle {
        id: mover
        overlayDrag: header.overlayDrag
        corner: header.corner
        accent: header.palette.highlight
        faintText: header.appTheme.faintText
        Layout.preferredWidth: 22
        Layout.fillHeight: true
        onMoved: to => header.moved(to)
        onStepsDone: header.stepsDone()
    }
    Label {
        text: header.title
        font.bold: true
        font.capitalization: Font.AllUppercase
        Layout.fillWidth: true
        elide: Text.ElideRight
    }
    ToolButton {
        objectName: "settingsButton"
        icon.name: header.appTheme.desktopIcons ? "configure" : ""
        icon.color: header.appTheme.iconTint
        icon.source: header.appTheme.iconSource("qml/icons/settings.svg")
        focusPolicy: Qt.NoFocus
        Accessible.name: "Settings"
        ToolTip.visible: hovered
        ToolTip.delay: 500
        ToolTip.text: "Settings"
        onClicked: header.settingsClicked()
    }
    ToolButton {
        objectName: "pinButton"
        icon.name: header.appTheme.desktopIcons ? "window-pin" : ""
        icon.color: header.appTheme.iconTint
        icon.source: header.appTheme.iconSource("qml/icons/pin.svg")
        // The style draws the checked (pinned) state as an active button.
        checkable: true
        checked: header.pinned
        focusPolicy: Qt.NoFocus
        onToggled: header.pinToggled(checked)
        ToolTip.visible: hovered
        ToolTip.delay: 500
        ToolTip.text: header.pinned ? "Pinned: close with ✕ or Esc" : "Keep open when clicking the game"
        // Accent bar under the pin while it's active.
        Rectangle {
            visible: header.pinned
            anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter; bottomMargin: 1 }
            width: parent.width - 10
            height: 2
            radius: 1
            color: header.palette.highlight
        }
    }
    ToolButton {
        objectName: "closeButton"
        icon.name: header.appTheme.desktopIcons ? "window-close" : ""
        icon.color: header.appTheme.iconTint
        icon.source: header.appTheme.iconSource("qml/icons/close.svg")
        focusPolicy: Qt.NoFocus
        onClicked: header.closeClicked()
    }
}

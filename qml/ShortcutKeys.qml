import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// A shortcut's keys, as the desktop lets them be set (`mode`): recorded with a click ("record",
// KDE), typed ("type", Windows), or only shown ("show", bound in the window manager's config).
ColumnLayout {
    id: sk
    // The window's AppTheme, for the faded and warning colours.
    required property var appTheme
    property string mode: "show"
    property string savedKeys
    // Keys picked but not saved yet: { keys, conflict }, or undefined.
    property var pending
    // What's typed in "type" mode and not saved yet, or undefined.
    property var typedKeys
    // Shown where the clear button goes, instead of it: a chat command of your own has its
    // delete button there (Backspace still clears its keys while recording).
    property Component action: null
    readonly property string keys: pending ? pending.keys : savedKeys
    readonly property bool recording: keyButton.recording
    // Recorded keys (Qt modifiers | key), to be checked before they're staged.
    signal combination(int key)
    signal cleared()
    signal typed(string text)
    spacing: 0

    RowLayout {
        spacing: 4
        Layout.alignment: Qt.AlignRight
        KeyButton {
            id: keyButton
            objectName: "keyButton"
            visible: sk.mode === "record"
            keys: sk.keys
            changed: sk.pending !== undefined && sk.pending.keys !== sk.savedKeys
            onCombination: key => sk.combination(key)
            onCleared: sk.cleared()
        }
        Loader {
            active: sk.action !== null
            visible: active
            sourceComponent: sk.action
        }
        ToolButton {
            id: clearButton
            visible: sk.mode === "record" && sk.action === null
            enabled: sk.keys !== ""
            opacity: enabled ? 1 : 0
            icon.name: sk.appTheme.desktopIcons ? "edit-clear" : ""
            icon.source: sk.appTheme.iconSource("qml/icons/clear.svg")
            ToolTip.visible: hovered
            ToolTip.text: "Remove this shortcut"
            onClicked: sk.cleared()
        }
        TextField {
            id: typedField
            objectName: "typedField"
            visible: sk.mode === "type"
            text: sk.typedKeys !== undefined ? sk.typedKeys : sk.savedKeys
            placeholderText: "unassigned"
            onTextEdited: sk.typed(text)
            Layout.preferredWidth: TextScale.pixels(170)
        }
        Label {
            visible: sk.mode === "show"
            text: sk.savedKeys || "unassigned"
            color: sk.savedKeys ? sk.palette.windowText : sk.appTheme.faintText
        }
    }
    Label {
        visible: sk.pending !== undefined && sk.pending.conflict !== ""
        text: sk.pending ? sk.pending.keys + " is used by " + sk.pending.conflict + ". Save moves it here." : ""
        color: sk.appTheme.caution
        font.pointSize: TextScale.points(8)
        wrapMode: Text.Wrap
        Layout.maximumWidth: 260
    }
}

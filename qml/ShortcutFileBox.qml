pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Hyprland's file of binds (`ShortcutFile`): until it's set up, where it goes, to confirm or
// change; after, the line that loads it, until Hyprland has; and, either way, any of our
// shortcuts the user's own config binds as well.
ColumnLayout {
    id: box
    // The window's AppTheme, for the warning colour.
    required property var appTheme
    // `ShortcutFile` from the shortcut list.
    property var file: ({ path: "", set_up: false, source_line: "", bound_elsewhere: "" })
    // How the line is copied; a test puts its own in place of the clipboard.
    property var copyText: text => clipboard.put(text)
    // Set up, and Hyprland hasn't loaded it yet.
    readonly property bool lineMissing: file.set_up && file.source_line !== ""
    signal useFile(string path)
    spacing: 6

    Label {
        visible: !box.file.set_up
        text: "Looting Glass can set these keys for you, in a file of its own that your Hyprland config loads with one line. It never reads or changes your own config. The file goes here:"
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    RowLayout {
        visible: !box.file.set_up
        spacing: 6
        Layout.fillWidth: true
        TextField {
            id: pathField
            objectName: "pathField"
            text: box.file.path
            font.family: "monospace"
            Layout.fillWidth: true
        }
        Button {
            objectName: "useButton"
            text: "Set up"
            onClicked: box.useFile(pathField.text)
        }
    }

    Label {
        visible: box.lineMissing
        text: "Add this line to your Hyprland config to load the shortcuts from " + box.file.path + ":"
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    RowLayout {
        visible: box.lineMissing
        spacing: 6
        Layout.fillWidth: true
        TextField {
            id: sourceLine
            objectName: "sourceLine"
            text: box.file.source_line
            readOnly: true
            selectByMouse: true
            font.family: "monospace"
            Layout.fillWidth: true
        }
        Button {
            objectName: "copyButton"
            text: "Copy"
            onClicked: box.copyText(sourceLine.text)
        }
    }

    Label {
        objectName: "boundElsewhere"
        visible: text !== ""
        text: box.file.bound_elsewhere
        color: box.appTheme.caution
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }

    Clipboard { id: clipboard }
}

import QtQuick
import QtQuick.Controls

// Copies `copied`, such as the price note, to the clipboard. Dimmed and inactive while there's
// nothing to copy (ResultButton says why).
ResultButton {
    id: copyBtn
    property string copied
    // How the text is copied; a test puts its own in place of the clipboard.
    property var copyText: text => clipboard.put(text)
    ready: copied !== ""
    rightPadding: 12
    Accessible.description: ready ? "" : "Nothing to copy yet"
    onClicked: if (ready) copyText(copied)
    contentItem: Label { text: copyBtn.label; color: copyBtn.labelColor }
    ToolTip.visible: hovered && ready
    ToolTip.text: copied
    Clipboard { id: clipboard }
}

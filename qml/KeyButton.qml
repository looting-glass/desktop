import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// A global shortcut's keys, recorded: click, then press the combination. Escape stops without
// a change, Backspace or Delete clears the keys, and a modifier alone only shows as held.
Button {
    id: kb
    property string keys
    // Shown with a dot until saved.
    property bool changed: false
    readonly property bool recording: activeFocus && listening
    property bool listening: false
    property int mods: 0
    readonly property int modMask: Qt.ControlModifier | Qt.ShiftModifier | Qt.AltModifier | Qt.MetaModifier
    // A combination was pressed (Qt modifiers | key), to be checked before it's staged.
    signal combination(int key)
    signal cleared()

    function modText(m) {
        const parts = []
        if (m & Qt.MetaModifier) parts.push("Meta")
        if (m & Qt.ControlModifier) parts.push("Ctrl")
        if (m & Qt.AltModifier) parts.push("Alt")
        if (m & Qt.ShiftModifier) parts.push("Shift")
        return parts.length ? parts.join("+") + "+" : "Press keys"
    }

    Layout.preferredWidth: TextScale.pixels(170)
    highlighted: recording
    text: recording ? modText(mods) + "…" : (keys || "None") + (changed ? " •" : "")
    font.bold: changed && !recording
    onClicked: {
        if (recording) return
        mods = 0
        listening = true
        forceActiveFocus()
    }
    onActiveFocusChanged: if (!activeFocus) listening = false
    Keys.onPressed: e => {
        if (!recording) return
        e.accepted = true
        const m = e.modifiers & modMask
        if ([Qt.Key_Control, Qt.Key_Shift, Qt.Key_Alt, Qt.Key_Meta, Qt.Key_AltGr, Qt.Key_Super_L, Qt.Key_Super_R].indexOf(e.key) >= 0) {
            mods = m
            return
        }
        listening = false
        if (e.key === Qt.Key_Escape && m === 0) return
        if ((e.key === Qt.Key_Backspace || e.key === Qt.Key_Delete) && m === 0) cleared()
        else combination(m | e.key)
    }
    Keys.onReleased: e => { if (recording) { mods = e.modifiers & modMask; e.accepted = true } }
}

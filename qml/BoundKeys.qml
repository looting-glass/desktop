pragma ComponentBehavior: Bound
import QtQuick

// A shortcut's keys in Settings → Shortcuts, showing and making changes through the window's
// ShortcutEdits.
ShortcutKeys {
    id: bound
    required property string shortcutId
    required property ShortcutEdits edits
    mode: edits.mode
    pending: edits.recorded[shortcutId]
    typedKeys: edits.typed[shortcutId]
    onRecordingChanged: edits.setRecording(recording)
    onCombination: key => edits.check(bound.shortcutId, key)
    onCleared: edits.stage(bound.shortcutId, 0, "", "")
    onTyped: text => edits.type(bound.shortcutId, text)
}

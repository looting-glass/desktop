pragma ComponentBehavior: Bound
import QtQuick

// The shortcut keys changed in Settings → Shortcuts and not saved yet. Keys are recorded where
// Looting Glass edits the desktop's shortcuts (KDE, Hyprland) and typed where it registers them
// itself (Windows); Settings saves both with Save, and Close discards them.
QtObject {
    // How keys are set here: "record", "type", or "show" where the desktop's own editor or config
    // sets them (ShortcutKeys).
    property string mode: "show"
    // Recorded keys by shortcut id: { key: Qt modifiers | key (0 for none), keys: "Ctrl+D" (empty
    // for none), conflict: who else uses them }.
    property var recorded: ({})
    // Typed keys by shortcut id, as typed.
    property var typed: ({})

    // A recorded combination, to be checked before it's staged: the answer comes back as
    // stage(), or as the reason it can't be used.
    signal checkRequested(string id, int key)
    // Keys started or stopped being recorded: the global shortcuts pause meanwhile, so the keys
    // pressed don't also trigger what they're bound to.
    signal recordingToggled(bool on)

    function check(id, key) { checkRequested(id, key) }
    function setRecording(on) { recordingToggled(on) }

    function stage(id, key, keys, conflict) {
        const r = Object.assign({}, recorded)
        r[id] = { key: key, keys: keys, conflict: conflict }
        recorded = r
    }

    function type(id, keys) {
        const t = Object.assign({}, typed)
        t[id] = keys
        typed = t
    }

    // The recorded keys to bind, by shortcut id (`Backend.bindShortcuts`).
    function recordedKeys() {
        const keys = {}
        for (const id in recorded)
            keys[id] = recorded[id].key
        return keys
    }

    function discardRecorded() { recorded = {} }
    function discardTyped() { typed = {} }
}

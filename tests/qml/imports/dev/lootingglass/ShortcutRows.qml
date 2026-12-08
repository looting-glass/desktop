pragma Singleton
import QtQuick

// Stands in for the Rust ShortcutRows model (src/shortcut_rows_model.rs) in the QML tests. The
// tests fill it the way the model's reset does (clear, then append), with its roles: id, section,
// description, line, onlyIn, inGame, keys and own.
ListModel {
    property bool editableHere: false
    property bool gameOnly: false
    // `platform::BindHelp` as JSON, empty before the shortcuts are listed.
    property string bindHelp: ""
    // `platform::ShortcutFile` as JSON, or empty for none.
    property string file: ""
    property string error: ""
}

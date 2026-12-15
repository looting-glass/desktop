pragma Singleton
import QtQuick

// Stands in for the Rust PaneMods model (src/pane_mods_model.rs) in the QML tests. The tests fill
// it the way the model's reset does (clear, then append), with its roles: text, kind,
// firstOfKind, rank, topRank, range, matched and yourRoll.
ListModel {}

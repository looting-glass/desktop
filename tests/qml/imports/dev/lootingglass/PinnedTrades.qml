pragma Singleton
import QtQuick

// Stands in for the Rust PinnedTrades model (src/pinned_trades_model.rs) in the QML tests. The
// tests fill it the way the model's reset does (clear, then append), with its roles: haveId,
// haveName, haveIcon, wantId, wantName and wantIcon.
ListModel {}

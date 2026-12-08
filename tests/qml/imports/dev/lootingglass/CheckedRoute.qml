pragma Singleton
import QtQuick

// Stands in for the Rust CheckedRoute model (src/checked_route_model.rs) in the QML tests. The
// tests fill it the way the model's reset does (clear, then append), with its roles: text and url
// ("" for none).
ListModel {}

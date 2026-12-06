pragma Singleton
import QtQuick

// Stands in for the Rust Listings model (src/listings_model.rs) in the QML tests. The tests fill it
// the way the model's reset does (clear, then append), with its roles: price, ilvl (0 for none),
// age, seller, stale and corrupted.
ListModel {}

pragma ComponentBehavior: Bound
import QtQuick
import dev.lootingglass

// What a dev run (docs/development.md) changes in the windows, decided here rather than in each
// binding that reads it.
QtObject {
    // LOOTINGGLASS_SNAPSHOT: pictures of the windows for docs/screenshots (Snapshotter).
    readonly property bool snapshot: Backend.snapshotDir !== ""
    // LOOTINGGLASS_MEASURE: the windows report their frames (`measure.rs`).
    readonly property bool measuring: Backend.measuring
    // Nobody is at the desktop: the overlay stays open when the focus goes elsewhere.
    readonly property bool unattended: snapshot || measuring
    // Pictures leave out what's private: other players' account names, paths on this machine.
    readonly property bool hidesPrivate: snapshot
    // Pictures show the whole overlay, not the height set for it.
    readonly property bool fitsContent: snapshot
}

pragma Singleton
import QtQuick

// Stands in for the Rust SearchFilters model (src/search_filters.rs) in the QML tests. The tests
// fill it the way the model's reset does (clear, then append) and edit a row the way its
// dataChanged does (setProperty), with its roles: label, tag, tooltip, enabled, hasMin, hasMax, min
// and max (the fields' text), tier (0 for none), section, firstInSection and sectionDetail.
ListModel {
    // How many of the filters are on and the tags they show, which the real model keeps in step
    // with its rows.
    property int enabledCount: 0
    property list<string> tags: []
}

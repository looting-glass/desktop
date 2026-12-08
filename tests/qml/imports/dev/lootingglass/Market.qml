pragma Singleton
import QtQuick

// Stands in for the Rust Market (src/market_bridge.rs) in the QML tests: searches a fixed list of
// items, and records what the currency window asks for.
QtObject {
    // The items search() looks through (`market::Item` as JSON gives them).
    property var items: []
    // The pinned trades isPinned() knows, as "have want" exchange ids.
    property var pinned: []
    property string conversion: ""
    property string error: ""
    property bool busy: false
    // What was asked, in order, such as ["load", "convert divine chaos 2"].
    property var calls: []

    signal pinnedTradesChanged()

    function record(call) { calls = calls.concat([call]) }
    // Every item whose name has `query` in it; the real search ranks by how well names fit.
    function search(query) {
        const q = query.toLowerCase()
        return JSON.stringify(items.filter(i => i.name.toLowerCase().includes(q)))
    }
    function load() { record("load") }
    function convert(have, want, amount) { record(["convert", have, want, amount].join(" ")) }
    function clear() { record("clear") }
    function check() { record("check") }
    function pin(have, want, on) { record(["pin", have, want, on].join(" ")) }
    function isPinned(have, want) { return pinned.includes(have + " " + want) }
    function item(id) { return JSON.stringify(items.find(i => i.id === id) || null) }
}

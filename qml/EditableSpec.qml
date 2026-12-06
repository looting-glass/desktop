import QtQuick
import "json.js" as Json
import "listingStatus.js" as ListingStatus

// The overlay's editable copy of a price check's search spec (`trade::Spec` as JSON). Edits change
// it, and nothing is sent until search(): players go down the list setting several bounds, and a
// request per edit would soon run into the trade API's rate limits.
QtObject {
    property var spec: null
    // Set in step with `spec` by load(): off while the spec changes, so a binding guarded by it
    // never reads into a null spec or a filter row the new spec doesn't have. A binding on
    // `spec !== null` could run after the bindings it guards, which then read `filters` of null.
    property bool hasSpec: false
    // Bumps on every edit, so bindings that read into the spec refresh.
    property int rev: 0
    // The edit the listings on screen were found with, and the one being searched for now.
    property int listedRev: 0
    property int searchingRev: 0
    // Edited since the listings were found: they're for the filters as they were. A search that
    // fails, or one still running, leaves it set.
    readonly property bool changed: rev !== listedRev
    // The listing status the check started with, which the Sellers option switches back to.
    property string startStatus: ""

    // A search on the spec as it is now, as JSON for `Backend.search`.
    signal searchRequested(string spec)

    // A new price check's spec ("" for none), which Rust is already searching.
    function load(json) {
        const next = Json.parse(json, null, "search spec")
        hasSpec = false
        spec = next
        hasSpec = next !== null
        startStatus = hasSpec ? next.status : ""
        rev++
        listedRev = searchingRev = rev
    }

    function search() {
        searchingRev = rev
        searchRequested(JSON.stringify(spec))
    }

    // The last search's listings are on screen.
    function listed() {
        listedRev = searchingRev
    }

    function toggleFilter(index) {
        spec.filters[index].enabled = !spec.filters[index].enabled
        rev++
    }

    // Typing a new min or max turns the filter on: a bound you set is one you want searched. An
    // edit that ends with the same value (clicking into a field and out again) changes nothing.
    function setBound(index, bound, value) {
        const filter = spec.filters[index]
        if (value === filter[bound]) return
        if (value !== null) filter.enabled = true
        filter[bound] = value
        rev++
    }

    function toggleBase() {
        spec.use_base = !spec.use_base
        rev++
    }

    // `next` is the state after the current one (`Backend.nextCorruptedSearch`).
    function setCorruptedSearch(next) {
        spec.search_corrupted = next
        rev++
    }

    // Any seller, for when too few listings show, and back. A check that started with any seller
    // comes back to the default.
    function toggleSellers() {
        if (spec.status !== "any")
            spec.status = "any"
        else if (startStatus !== "any")
            spec.status = startStatus
        else
            spec.status = ListingStatus.defaultName
        rev++
    }
}

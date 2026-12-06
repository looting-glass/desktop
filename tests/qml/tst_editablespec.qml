import QtQuick
import QtTest
import "../../qml"

// The overlay's search spec: edits change it without searching, Search sends it once, and it
// counts as changed until listings for the edits are on screen.
TestCase {
    name: "EditableSpec"

    EditableSpec { id: editable }
    // The overlay's filter list: a row per filter, each reading its filter from the spec.
    Item {
        Repeater {
            id: filterRows
            model: editable.hasSpec ? editable.spec.filters : []
            Item {
                required property int index
                readonly property bool on: { editable.rev; return editable.spec.filters[index].enabled }
            }
        }
    }
    SignalSpy { id: searches; target: editable; signalName: "searchRequested" }

    // A rare's spec as `trade::prepare` sends it, cut down to what the edits touch.
    readonly property string checked: JSON.stringify({
        base: "Slink Boots", use_base: false, search_corrupted: "any", status: "securable",
        filters: [
            { id: "explicit.stat_3299347043", label: "+52 to maximum Life", enabled: true, min: 46, max: 58 },
            { id: "explicit.stat_4220027924", label: "+31% to Cold Resistance", enabled: false, min: 27, max: 35 },
        ],
    })

    function init() {
        editable.load(checked)
        searches.clear()
    }

    function lastSearch() {
        return JSON.parse(searches.signalArguments[searches.count - 1][0])
    }

    function test_a_new_check_is_unchanged() {
        verify(editable.hasSpec)
        verify(!editable.changed)
        editable.toggleFilter(0)
        editable.load("")
        verify(!editable.hasSpec)
        verify(!editable.changed)
    }

    function test_the_filter_list_empties_and_refills_with_the_spec() {
        compare(filterRows.count, 2)
        editable.load("")
        compare(filterRows.count, 0, "no rows without a spec")
        editable.load(checked)
        compare(filterRows.count, 2, "and come back with the next check")
    }

    function test_edits_do_not_search() {
        editable.toggleFilter(1)
        editable.setBound(0, "max", 60)
        editable.toggleBase()
        editable.setCorruptedSearch("no")
        editable.toggleSellers()
        compare(searches.count, 0, "going down the list costs no requests")
        verify(editable.changed)
    }

    function test_search_sends_the_edits_once() {
        editable.toggleFilter(1)
        editable.setBound(0, "max", 60)
        editable.toggleSellers()
        editable.search()
        compare(searches.count, 1)
        const sent = lastSearch()
        compare(sent.filters[1].enabled, true)
        compare(sent.filters[0].max, 60)
        compare(sent.status, "any")
        verify(editable.changed, "the old listings are still on screen")
        editable.listed()
        verify(!editable.changed, "the listings are for these filters now")
    }

    function test_failed_search_leaves_it_changed() {
        editable.toggleFilter(1)
        editable.search()
        // A search error leaves the old listings on screen and never calls listed().
        verify(editable.changed)
    }

    function test_edit_during_a_search_stays_changed() {
        editable.toggleFilter(1)
        editable.search()
        editable.setBound(0, "max", 60)
        editable.listed()
        verify(editable.changed, "the listings are for the filters before that edit")
    }

    function test_each_edit_refreshes_bindings() {
        const rev = editable.rev
        editable.toggleFilter(0)
        editable.toggleSellers()
        compare(editable.rev, rev + 2)
    }

    function test_new_bound_turns_the_filter_on() {
        editable.setBound(1, "min", 30)
        compare(editable.spec.filters[1].enabled, true)
        compare(editable.spec.filters[1].min, 30)
    }

    function test_cleared_bound_leaves_the_filter_as_it_was() {
        editable.setBound(1, "min", null)
        compare(editable.spec.filters[1].enabled, false)
        compare(editable.spec.filters[1].min, null)
        verify(editable.changed)
    }

    function test_same_value_changes_nothing() {
        const rev = editable.rev
        editable.setBound(1, "min", 27)
        verify(!editable.changed, "clicking into a field and out again isn't an edit")
        compare(editable.rev, rev)
        compare(editable.spec.filters[1].enabled, false)
    }

    function test_new_check_drops_unsearched_edits() {
        editable.toggleFilter(0)
        editable.load(checked)
        verify(!editable.changed)
        compare(editable.spec.filters[0].enabled, true)
    }
}

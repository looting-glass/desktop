import QtQuick
import QtTest
import "../../qml"

// The row under the overlay's filters: Search reports its press, and is lit while the listings
// are for older filters.
Item {
    width: 380
    height: 120

    ResultActions {
        id: actions
        width: parent.width
        appTheme: TestTheme {}
        status: "Matched: 13"
    }

    SignalSpy { id: searches; target: actions; signalName: "searchClicked" }

    TestCase {
        name: "ResultActions"
        when: windowShown

        function init() {
            actions.busy = false
            actions.filtersChanged = false
            searches.clear()
        }

        function test_search_reports_each_press() {
            const search = findChild(actions, "searchButton")
            mouseClick(search)
            compare(searches.count, 1)
            verify(search.activeFocus, "so a bound being typed is applied first")
        }

        function test_search_stays_pressable_while_busy() {
            actions.busy = true
            mouseClick(findChild(actions, "searchButton"))
            compare(searches.count, 1, "the overlay sends it once the running search is done")
        }

        function test_search_is_lit_while_the_filters_changed() {
            const search = findChild(actions, "searchButton")
            verify(!search.highlighted)
            actions.filtersChanged = true
            verify(search.highlighted)
        }
    }
}

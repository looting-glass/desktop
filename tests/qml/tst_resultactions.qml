import QtQuick
import QtTest
import "../../qml"

// The rows under the overlay's filters: Search reports its press, and is lit while the listings
// are for older filters; the suggested price shares its line with the item's links.
Item {
    width: 380
    height: 120

    ResultActions {
        id: actions
        width: parent.width
        appTheme: TestTheme {}
        status: "Matched: 13"
        suggestion: "List at about 4 exalted"
        infoLabel: "poedb"
        infoUrl: "https://poe2db.tw/us/Corvus_Mantle"
        tradeUrl: "https://www.pathofexile.com/trade2/search/poe2/Standard/abc"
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

        function test_the_suggestion_shares_the_links_line() {
            const suggestion = findChild(actions, "suggestion")
            const trade = findChild(actions, "tradeButton")
            const middle = item => item.mapToItem(actions, 0, item.height / 2).y
            compare(middle(suggestion), middle(trade))
            verify(suggestion.mapToItem(actions, suggestion.width, 0).x <= trade.mapToItem(actions, 0, 0).x)
        }

        function test_a_long_suggestion_is_cut_short_beside_the_links() {
            actions.suggestion = "Too few recent listings to price, however long this text gets"
            const suggestion = findChild(actions, "suggestion")
            tryVerify(() => suggestion.truncated)
            verify(suggestion.mapToItem(actions, suggestion.width, 0).x <= findChild(actions, "tradeButton").mapToItem(actions, 0, 0).x)
        }
    }
}

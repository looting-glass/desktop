import QtQuick
import QtQuick.Controls
import QtTest
import "../../qml"

// The rows under the overlay's filters: Search reports its press, and is lit while the listings
// are for older filters; Widen beside it reports its clicks and says how far it spreads; the
// suggested price shares its line with the item's links.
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
    SignalSpy { id: widens; target: actions; signalName: "widenToggled" }

    TestCase {
        name: "ResultActions"
        when: windowShown

        function init() {
            actions.busy = false
            actions.filtersChanged = false
            actions.spec = { can_widen: true, widened: false, stat_tolerance: 20, widened_tolerance: 40 }
            searches.clear()
            widens.clear()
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

        function test_widen_sits_beside_search_and_reports_each_click() {
            const widen = findChild(actions, "widenOption")
            const search = findChild(actions, "searchButton")
            const middle = item => item.mapToItem(actions, 0, item.height / 2).y
            verify(widen.visible)
            fuzzyCompare(middle(widen), middle(search), 1, "on one line, centred to the pixel")
            mouseClick(widen)
            compare(widens.count, 1)
            compare(searches.count, 0, "it only changes the filters: Search sends them")
        }

        function test_widen_shows_whether_it_is_on_and_how_far_it_spreads() {
            const widen = findChild(actions, "widenOption")
            verify(!widen.on)
            compare(widen.ToolTip.text, "Search 40% either side of each roll, and 40% below defences and weapon stats")
            actions.spec = { can_widen: true, widened: true, stat_tolerance: 10, widened_tolerance: 20 }
            verify(widen.on)
            compare(widen.ToolTip.text, "Back to the 10% in Settings")
        }

        function test_widen_is_hidden_when_there_is_nothing_to_spread() {
            actions.spec = { can_widen: false, widened: false, stat_tolerance: 20, widened_tolerance: 40 }
            verify(!findChild(actions, "widenOption").visible)
            actions.spec = null
            verify(!findChild(actions, "widenOption").visible, "before a check")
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

import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"

// The currency window: what you have and want ask Market for a conversion once typing settles,
// trades pin to the sidebar, and a route is checked on the exchange only when asked.
Item {
    width: 100
    height: 100

    CurrencyWindow { id: currency }

    TestCase {
        name: "CurrencyWindow"
        when: windowShown

        readonly property var divine: ({ id: "divine", name: "Divine Orb", icon: "", price: "180 chaos", change: "" })
        readonly property var exalted: ({ id: "exalted", name: "Exalted Orb", icon: "", price: "12 chaos", change: "" })
        readonly property var point: ({ icon: "", text: "1 Divine Orb" })

        function init() {
            Market.items = [divine, exalted]
            Market.pins = ""
            Market.conversion = ""
            Market.checked = ""
            Market.error = ""
            Market.busy = false
            currency.show()
            waitForRendering(currency.contentItem)
            // Empty fields, and the "clear" the change brings once it settles, so nothing is
            // pending when a test starts.
            have().item = exalted
            have().item = null
            want().item = null
            amount().text = "1"
            tryVerify(() => Market.calls[Market.calls.length - 1] === "clear")
            Market.calls = []
        }
        function cleanup() {
            currency.hide()
            Backend.gameLabel = "PoE 1 · Standard"
            Market.calls = []
        }

        function find(name) { return findChild(currency.contentItem, name) }
        function have() { return find("have") }
        function want() { return find("want") }
        function amount() { return find("amount") }
        function conversion(fields) {
            return JSON.stringify(Object.assign({ direct: [point], better: [], better_title: "", steps_to_check: 1, note: "", rates: "" }, fields))
        }

        function test_opening_loads_the_history() {
            currency.hide()
            Market.calls = []
            currency.show()
            compare(Market.calls, ["load"])
        }

        function test_a_conversion_is_asked_for_once_typing_settles() {
            have().item = exalted
            want().item = divine
            tryCompare(Market, "calls", ["convert exalted divine 1"])
            Market.calls = []
            mouseClick(amount())
            keyClick(Qt.Key_End)
            for (const key of [Qt.Key_0, Qt.Key_0]) keyClick(key)
            compare(Market.calls, [], "not on every key")
            tryCompare(Market, "calls", ["convert exalted divine 100"])
        }

        function test_nothing_to_convert_clears_the_answer() {
            have().item = exalted
            tryCompare(Market, "calls", ["clear"], 1000, "nothing wanted yet")
        }

        function test_pinning_needs_both_and_follows_the_sidebar() {
            const pin = find("pinTrade")
            verify(!pin.enabled)
            have().item = exalted
            want().item = divine
            tryCompare(Market, "calls", ["convert exalted divine 1"])
            Market.calls = []
            mouseClick(pin)
            compare(Market.calls, ["pin exalted divine true"])
            Market.pins = JSON.stringify([{ have: exalted, want: divine }])
            compare(pin.text, "Unpin")
            mouseClick(pin)
            compare(Market.calls, ["pin exalted divine true", "pin exalted divine false"])
        }

        function test_a_pinned_trade_fills_both_fields_and_unpins() {
            Market.pins = JSON.stringify([{ have: exalted, want: divine }])
            waitForRendering(currency.contentItem)
            const row = find("pinList").itemAtIndex(0)
            mouseClick(row, 20, 10)
            compare(have().item.id, "exalted")
            compare(want().item.id, "divine")
            tryCompare(Market, "calls", ["convert exalted divine 1"])
            Market.calls = []
            mouseClick(findChild(row, "unpin"))
            compare(Market.calls, ["pin exalted divine false"])
        }

        function test_a_route_is_checked_only_when_asked() {
            have().item = exalted
            want().item = divine
            Market.conversion = conversion({ better: [point, point], better_title: "11% more through Chaos Orb", steps_to_check: 2 })
            const check = find("checkRoute")
            compare(check.text, "Check on the exchange (2 trade requests)")
            verify(!check.enabled, "not while a changed field is about to replace the route")
            tryVerify(() => check.enabled)
            Market.busy = true
            verify(!check.enabled, "nor while a check runs")
            Market.busy = false
            Market.calls = []
            mouseClick(check)
            compare(Market.calls, ["check"])
        }

        function test_a_market_error_shows() {
            Market.error = "The exchange history couldn't be loaded."
            verify(find("marketError").visible)
            compare(find("marketError").text, "The exchange history couldn't be loaded.")
        }

        function test_another_game_starts_over() {
            have().item = exalted
            want().item = divine
            tryCompare(Market, "calls", ["convert exalted divine 1"])
            Market.calls = []
            Backend.gameLabel = "PoE 2 · Standard"
            compare(have().item, null)
            compare(want().item, null)
            compare(Market.calls.slice(0, 2), ["clear", "load"])
        }
    }
}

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
            Market.pinned = []
            PinnedTrades.clear()
            Market.conversion = ""
            CheckedRoute.clear()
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
            Backend.textScale = 1
            Market.calls = []
        }

        function find(name) { return findChild(currency.contentItem, name) }
        function have() { return find("have") }
        function want() { return find("want") }
        function amount() { return find("amount") }
        // Shows `exalted` into `divine` pinned, as the models' reset and Market's signal do.
        function pinExaltedIntoDivine() {
            PinnedTrades.append({ haveId: "exalted", haveName: "Exalted Orb", haveIcon: "", wantId: "divine", wantName: "Divine Orb", wantIcon: "" })
            Market.pinned = ["exalted divine"]
            Market.pinnedTradesChanged()
        }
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
            pinExaltedIntoDivine()
            compare(pin.text, "Unpin")
            mouseClick(pin)
            compare(Market.calls, ["pin exalted divine true", "pin exalted divine false"])
        }

        function test_the_pin_button_follows_is_pinned() {
            have().item = exalted
            want().item = divine
            const pin = find("pinTrade")
            compare(pin.text, "Pin trade")
            pinExaltedIntoDivine()
            compare(pin.text, "Unpin", "Market says the pins changed")
            want().item = exalted
            compare(pin.text, "Pin trade", "another trade in the fields")
            want().item = divine
            compare(pin.text, "Unpin")
            Market.pinned = []
            Market.pinnedTradesChanged()
            compare(pin.text, "Pin trade", "unpinned")
        }

        function test_pins_show_and_disappear() {
            const hint = find("pinHint")
            verify(hint.visible, "no pins: the hint says how to pin one")
            pinExaltedIntoDivine()
            const list = find("pinList")
            compare(list.count, 1)
            verify(!hint.visible)
            waitForRendering(currency.contentItem)
            compare(list.itemAtIndex(0).Accessible.name, "Exalted Orb into Divine Orb")
            PinnedTrades.clear()
            compare(list.count, 0)
            verify(hint.visible)
        }

        function test_a_pinned_trade_fills_both_fields_and_unpins() {
            pinExaltedIntoDivine()
            waitForRendering(currency.contentItem)
            const row = find("pinList").itemAtIndex(0)
            mouseClick(row, 20, 10)
            compare(have().item, exalted, "Market gives the whole item for the field")
            compare(want().item, divine)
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

        function test_the_checked_route_replaces_cleanly() {
            const route = find("checkedRoute")
            const shown = () => Array.from({ length: route.count }, (_, i) => findChild(route.itemAt(i), "stepText").text)
            CheckedRoute.append({ text: "300 Exalted Orb → 16.7 Chaos Orb", url: "https://trade/1" })
            CheckedRoute.append({ text: "16.7 Chaos Orb → 0.83 Divine Orb", url: "https://trade/2" })
            compare(shown(), ["300 Exalted Orb → 16.7 Chaos Orb", "16.7 Chaos Orb → 0.83 Divine Orb"])
            CheckedRoute.clear()
            CheckedRoute.append({ text: "Exalted Orb → Divine Orb: nobody offers this right now", url: "" })
            compare(shown(), ["Exalted Orb → Divine Orb: nobody offers this right now"])
            verify(!findChild(route.itemAt(0), "openStep").visible, "no search to open")
            CheckedRoute.clear()
            compare(route.count, 0)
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

        function test_text_follows_the_size_chosen_in_settings() {
            const atM = currency.font.pointSize
            Backend.textScale = 1.3
            fuzzyCompare(currency.font.pointSize, atM * 1.3, 1e-6)
        }
    }
}

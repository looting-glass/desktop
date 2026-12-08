import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"

// Picking an item in the currency window: type to search, or open the list and choose with the
// mouse or the arrow keys and Enter.
Item {
    id: root
    width: 400
    height: 400

    ItemPicker {
        id: picker
        width: 300
        appTheme: TestTheme {}
    }

    TestCase {
        name: "ItemPicker"
        when: windowShown

        readonly property var divine: ({ id: "divine", name: "Divine Orb", icon: "", price: "180 chaos", change: "" })
        readonly property var chaos: ({ id: "chaos", name: "Chaos Orb", icon: "", price: "", change: "" })
        readonly property var exalted: ({ id: "exalted", name: "Exalted Orb", icon: Qt.resolvedUrl("item-icon.png").toString(), price: "12 chaos", change: "+3%" })

        function init() {
            Market.items = [divine, chaos, exalted]
            picker.item = null
            // Away from the field, which closes the list.
            root.forceActiveFocus()
        }

        function field() { return findChild(picker, "searchField") }
        function list() { return findChild(picker, "results") }
        function resultIds() {
            const ids = []
            for (let i = 0; i < picker.results.count; ++i) ids.push(picker.results.get(i).itemId)
            return ids
        }

        function test_focusing_lists_everything() {
            mouseClick(field())
            compare(resultIds(), ["divine", "chaos", "exalted"])
        }

        function test_typing_narrows_and_enter_picks_the_first() {
            mouseClick(field())
            for (const key of [Qt.Key_C, Qt.Key_H]) keyClick(key)
            compare(resultIds(), ["chaos"])
            keyClick(Qt.Key_Return)
            compare(picker.item.id, "chaos")
            compare(field().text, "Chaos Orb")
        }

        function test_arrow_keys_move_through_the_list() {
            mouseClick(field())
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            compare(picker.item.id, "chaos", "the second entry")
        }

        function test_a_click_picks_an_entry() {
            mouseClick(field())
            waitForRendering(list())
            mouseClick(list().itemAtIndex(2))
            compare(picker.item.id, "exalted")
            compare(field().text, "Exalted Orb")
        }

        function test_a_chosen_entry_is_the_whole_item() {
            // A field no role carries, so only Market.item can give it.
            const listed = Object.assign({ detail: "listed" }, exalted)
            Market.items = [divine, chaos, listed]
            mouseClick(field())
            for (const key of [Qt.Key_E, Qt.Key_X]) keyClick(key)
            keyClick(Qt.Key_Return)
            compare(picker.item, listed)
        }

        function test_escape_goes_back_to_the_picked_item() {
            picker.item = divine
            mouseClick(field())
            keyClick(Qt.Key_X)
            keyClick(Qt.Key_Escape)
            compare(field().text, "Divine Orb")
            compare(picker.item.id, "divine", "nothing else picked")
        }

        function test_leaving_the_field_shows_the_picked_item() {
            picker.item = exalted
            mouseClick(field())
            keyClick(Qt.Key_D)
            root.forceActiveFocus()
            compare(field().text, "Exalted Orb")
        }

        function test_no_matches_says_so() {
            mouseClick(field())
            keyClick(Qt.Key_Q)
            verify(findChild(picker, "noMatches").visible)
            compare(findChild(picker, "noMatches").text, "No matches")
            keyClick(Qt.Key_Return)
            compare(picker.item, null, "Enter picks nothing")
        }
    }
}

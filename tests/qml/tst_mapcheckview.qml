import QtQuick
import QtTest
import "../../qml"

// The map check in the overlay: clicking a mod asks for its next mark, and the stash search's
// notice says how to use it once it's copied.
Item {
    width: 380
    height: 400

    function sampleMap() {
        return {
            class: "Maps", tier: 12, corrupted: false, bonuses: [["Item Rarity", 28]],
            deadly: 1, annoying: 1,
            mods: [
                { text: "44% more Monster Life", template: "#% more Monster Life", level: "deadly" },
                { text: "Area contains a Mirage", template: "Area contains a Mirage", level: "annoying" },
                { text: "20% increased Magic Monsters", template: "#% increased Magic Monsters", level: "" },
            ],
            search: { text: "\"!more mon\"", how_to: "Paste it into the stash search.", notice: "Leaves out 1 deadly mod.", warn: false },
        }
    }

    MapCheckView {
        id: view
        width: parent.width
        appTheme: TestTheme {}
        map: sampleMap()
    }

    SignalSpy { id: marks; target: view; signalName: "marked" }

    TestCase {
        name: "MapCheckView"
        when: windowShown

        function init() {
            view.map = sampleMap()
            findChild(view, "stashSearchCopy").copyText = text => {}
            marks.clear()
        }

        // The row that shows `text`, found by its label.
        function modRow(text) {
            const label = findLabel(view, text)
            verify(label, text)
            return label.parent.parent
        }
        function findLabel(item, text) {
            if (item.text === text) return item
            for (const child of item.children) {
                const found = findLabel(child, text)
                if (found) return found
            }
            return null
        }

        function test_clicks_step_through_the_marks_data() {
            return [
                { tag: "neutral to annoying", mod: "20% increased Magic Monsters", next: "annoying" },
                { tag: "annoying to deadly", mod: "Area contains a Mirage", next: "deadly" },
                { tag: "deadly to neutral", mod: "44% more Monster Life", next: "" },
            ]
        }
        function test_clicks_step_through_the_marks(data) {
            mouseClick(modRow(data.mod))
            compare(marks.count, 1)
            compare(marks.signalArguments[0][1], data.next)
        }

        function test_a_click_names_the_mod_by_its_template() {
            mouseClick(modRow("44% more Monster Life"))
            compare(marks.signalArguments[0][0], "#% more Monster Life", "so the mark covers every roll")
        }

        function test_the_count_says_what_is_marked() {
            compare(findChild(view, "markCount").text, "1 deadly mod · 1 annoying")
            view.map = Object.assign(sampleMap(), { deadly: 0, annoying: 2 })
            compare(findChild(view, "markCount").text, "2 annoying mods")
            view.map = Object.assign(sampleMap(), { deadly: 0, annoying: 0 })
            compare(findChild(view, "markCount").text, "No marked mods")
        }

        function test_copying_the_search_says_where_it_goes_until_the_next_map() {
            const notice = findChild(view, "searchNotice")
            compare(notice.text, "Leaves out 1 deadly mod.")
            mouseClick(findChild(view, "stashSearchCopy"))
            compare(notice.text, "Paste it into the stash search. Leaves out 1 deadly mod.")
            view.map = sampleMap()
            compare(notice.text, "Leaves out 1 deadly mod.", "a new map hasn't been copied yet")
        }

        function test_no_search_while_it_is_built() {
            view.map = Object.assign(sampleMap(), { search: null })
            verify(!findChild(view, "searchNotice").visible)
            verify(!findChild(view, "stashSearchCopy").ready, "nothing to copy yet")
        }
    }
}

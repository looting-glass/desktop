import QtQuick
import QtTest
import "../../qml"

// The overlay's filters: clicks edit the EditableSpec, groups fold away, and the whole list folds
// behind one button.
Item {
    width: 380
    height: 600

    readonly property string sampleSpec: JSON.stringify({
        class: "Boots", base: "Slink Boots", category: "armour.boots", use_base: false,
        search_corrupted: "any", status: "securable",
        filters: [
            { id: "pseudo.pseudo_total_life", label: "+52 total maximum Life", tag: "pseudo", enabled: true, min: 41, max: 63 },
            { id: "explicit.stat_1", label: "25% increased Movement Speed", tag: "explicit", enabled: false, min: 20, max: 30 },
            { id: "explicit.stat_2", label: "+30% to Cold Resistance", tag: "explicit", enabled: false, min: 24, max: 38 },
        ],
    })

    EditableSpec { id: editable }

    FilterEditor {
        id: editor
        width: parent.width
        appTheme: TestTheme {}
        editable: editable
    }

    SignalSpy { id: corrupted; target: editor; signalName: "corruptedSearchClicked" }

    TestCase {
        name: "FilterEditor"
        when: windowShown

        function init() {
            editable.load(sampleSpec)
            editor.expanded = true
            editor.collapsed = {}
            corrupted.clear()
            waitForRendering(editor)
        }

        function rows() {
            const found = []
            const walk = item => {
                if (item.filter !== undefined && item.boundEdited !== undefined) found.push(item)
                for (const child of item.children) walk(child)
            }
            walk(editor)
            return found
        }
        function visibleRows() { return rows().filter(r => r.visible && r.parent.visible) }
        function sectionHeader(title) {
            const found = []
            const walk = item => {
                if (item.title === title && item.folded !== undefined) found.push(item)
                for (const child of item.children) walk(child)
            }
            walk(editor)
            return found[0]
        }

        function test_hidden_until_there_is_a_spec() {
            editable.load("")
            verify(!editor.visible)
            editable.load(sampleSpec)
            verify(editor.visible)
        }

        function test_clicking_a_row_edits_the_spec() {
            mouseClick(rows()[1], 40, rows()[1].height / 2)
            verify(editable.spec.filters[1].enabled)
            verify(editable.changed, "the listings are for the old filters now")
            verify(rows()[1].on)
        }

        function test_a_group_folds_away_with_its_count_kept() {
            const mods = sectionHeader("Mods")
            compare(mods.detail, "0 of 2")
            mouseClick(mods)
            compare(visibleRows().length, 1, "only the totals' row is left")
            verify(mods.visible, "the heading stays, to unfold it again")
            mouseClick(rows()[0], 40, rows()[0].height / 2)
            compare(sectionHeader("Totals (pseudo stats)").detail, "0 of 1")
        }

        function test_the_button_folds_the_whole_list() {
            const button = findChild(editor, "foldButton")
            compare(button.text, "Collapse")
            mouseClick(button)
            compare(visibleRows().length, 0)
            verify(!findChild(editor, "baseOption").visible)
            compare(button.text, "Show filters")
            mouseClick(button)
            compare(visibleRows().length, 3)
        }

        function test_folded_stays_folded_for_the_next_item() {
            mouseClick(findChild(editor, "foldButton"))
            editable.load(sampleSpec)
            compare(visibleRows().length, 0)
        }

        function test_folded_with_no_filters_shows_nothing() {
            mouseClick(findChild(editor, "foldButton"))
            const spec = JSON.parse(sampleSpec)
            spec.filters = []
            editable.load(JSON.stringify(spec))
            verify(!editor.visible, "no gap where the filters would be")
        }

        function test_the_base_option_switches_to_the_base_type() {
            const base = findChild(editor, "baseOption")
            compare(base.text, "Any Boots (click for Slink Boots only)")
            mouseClick(base)
            verify(editable.spec.use_base)
            compare(base.text, "Base: Slink Boots")
        }

        function test_sellers_show_the_status_searched_and_switch_to_any_and_back() {
            const sellers = findChild(editor, "sellersOption")
            compare(sellers.text, "Sellers: instant buyout")
            mouseClick(sellers)
            compare(editable.spec.status, "any")
            compare(sellers.text, "Sellers: any")
            mouseClick(sellers)
            compare(editable.spec.status, "securable")
        }

        function test_sellers_switch_back_to_the_status_the_check_started_with() {
            const spec = JSON.parse(sampleSpec)
            spec.status = "available"
            editable.load(JSON.stringify(spec))
            const sellers = findChild(editor, "sellersOption")
            compare(sellers.text, "Sellers: instant buyout and in person")
            mouseClick(sellers)
            mouseClick(sellers)
            compare(editable.spec.status, "available")
        }

        function test_sellers_from_a_check_on_any_switch_to_instant_buyout() {
            const spec = JSON.parse(sampleSpec)
            spec.status = "any"
            editable.load(JSON.stringify(spec))
            mouseClick(findChild(editor, "sellersOption"))
            compare(editable.spec.status, "securable")
        }

        function test_corrupted_asks_for_its_next_state() {
            mouseClick(findChild(editor, "corruptedOption"))
            compare(corrupted.count, 1)
            compare(corrupted.signalArguments[0][0], "any")
        }
    }
}

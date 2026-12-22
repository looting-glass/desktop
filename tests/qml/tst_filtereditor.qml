import QtQuick
import QtQuick.Controls
import QtTest
import "../../qml"

// The overlay's filters on a plain spec and a model with the Rust SearchFilters model's roles:
// clicks and typed bounds come out as edit signals, the rows keep their delegates (and focus) when
// a row is edited, groups fold away, and the whole list folds behind one button.
Item {
    id: root
    // The room the editor has; a test narrows it.
    property int editorWidth: 380
    width: 380
    height: 600

    readonly property var sampleSpec: ({
        class: "Boots", base: "Slink Boots", category: "armour.boots", use_base: false,
        search_corrupted: "any", search_rarity: "rare", search_unidentified: "no", status: "securable",
    })
    // The rows SearchFilters gives for the sample's filters.
    readonly property var sampleRows: [
        { label: "+52 total maximum Life", tag: "", tooltip: "+52 total maximum Life", enabled: true,
          hasMin: true, hasMax: true, min: "41", max: "63", tier: 0, section: "Totals (pseudo stats)",
          firstInSection: true, sectionDetail: "1 of 1" },
        { label: "25% increased Movement Speed", tag: "T1", tooltip: "25% increased Movement Speed\nT1",
          enabled: false, hasMin: true, hasMax: true, min: "20", max: "30", tier: 1, section: "Mods",
          firstInSection: true, sectionDetail: "0 of 2" },
        { label: "+30% to Cold Resistance", tag: "Fractured", tooltip: "+30% to Cold Resistance\nFractured",
          enabled: false, hasMin: true, hasMax: true, min: "24", max: "38", tier: 0, section: "Mods",
          firstInSection: false, sectionDetail: "" },
    ]

    // The model's `tags`, as SearchFilters gives them for its rows.
    ListModel {
        id: filters
        property list<string> tags: []
    }

    FilterEditor {
        id: editor
        width: root.editorWidth
        appTheme: TestTheme {}
        spec: null
        hasSpec: false
        filters: filters
    }

    // Plays Rust's part for the focus test: a bound set comes back as its row edited.
    Connections {
        id: applyBounds
        target: editor
        enabled: false
        function onBoundSet(index, bound, value) {
            filters.setProperty(index, bound, String(value))
            filters.setProperty(index, "enabled", true)
        }
    }

    SignalSpy { id: filterToggled; target: editor; signalName: "filterToggled" }
    SignalSpy { id: boundSet; target: editor; signalName: "boundSet" }
    SignalSpy { id: boundCleared; target: editor; signalName: "boundCleared" }
    SignalSpy { id: baseToggled; target: editor; signalName: "baseToggled" }
    SignalSpy { id: corrupted; target: editor; signalName: "corruptedSearchClicked" }
    SignalSpy { id: unidentified; target: editor; signalName: "unidentifiedSearchClicked" }
    SignalSpy { id: sellers; target: editor; signalName: "sellersClicked" }
    SignalSpy { id: rarityChosen; target: editor; signalName: "rarityChosen" }

    // A new check's spec (null for none) and filter rows, set as the overlay sets them: the spec
    // with its guard, the rows as the model's reset gives them.
    function show(spec, rows) {
        editor.hasSpec = false
        editor.spec = spec === null ? null : JSON.parse(JSON.stringify(spec))
        editor.hasSpec = spec !== null
        filters.clear()
        for (const row of rows) filters.append(row)
        filters.tags = [...new Set(rows.map(row => row.tag).filter(tag => tag !== ""))]
    }
    // The spec after an edit of its options, as Rust sets it again: a new object.
    function editSpec(change) {
        const next = JSON.parse(JSON.stringify(editor.spec))
        change(next)
        editor.spec = next
    }
    function withSpec(change) {
        const spec = JSON.parse(JSON.stringify(sampleSpec))
        change(spec)
        return spec
    }

    TestCase {
        name: "FilterEditor"
        when: windowShown

        function init() {
            show(sampleSpec, sampleRows)
            root.editorWidth = 380
            editor.expanded = true
            editor.collapsed = {}
            applyBounds.enabled = false
            for (const spy of [filterToggled, boundSet, boundCleared, baseToggled, corrupted, unidentified, sellers, rarityChosen]) spy.clear()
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
        function clickRow(row) { mouseClick(row, 40, row.height / 2) }
        // Type `text` into a row's empty "min" or "max" field, leaving the focus there.
        function typeInto(row, bound, text) {
            const field = findChild(row, bound + "Field")
            mouseClick(field)
            field.selectAll()
            keyClick(Qt.Key_Delete)
            for (const c of text) keyClick(c)
            return field
        }

        function test_hidden_until_there_is_a_spec() {
            show(null, [])
            verify(!editor.visible)
            show(sampleSpec, sampleRows)
            verify(editor.visible)
        }

        function test_clicking_a_row_asks_to_toggle_its_filter() {
            clickRow(rows()[1])
            compare(filterToggled.count, 1)
            compare(filterToggled.signalArguments[0][0], 1)
            verify(!rows()[1].on, "the model says what's on, and it hasn't changed")
        }

        function test_a_typed_bound_is_set_when_the_field_is_left() {
            typeInto(rows()[1], "min", "25")
            compare(boundSet.count, 0, "nothing while typing")
            keyClick(Qt.Key_Tab)
            compare(boundSet.count, 1)
            compare(boundSet.signalArguments[0][0], 1)
            compare(boundSet.signalArguments[0][1], "min")
            compare(boundSet.signalArguments[0][2], 25)
        }

        function test_an_emptied_bound_is_cleared() {
            typeInto(rows()[1], "max", "")
            keyClick(Qt.Key_Tab)
            compare(boundSet.count, 0)
            compare(boundCleared.count, 1)
            compare(boundCleared.signalArguments[0][0], 1)
            compare(boundCleared.signalArguments[0][1], "max")
        }

        function test_an_edited_row_keeps_every_delegate_and_shows_the_edit() {
            const before = rows()
            filters.setProperty(1, "enabled", true)
            const after = rows()
            compare(after.length, before.length)
            for (let i = 0; i < after.length; i++)
                verify(after[i] === before[i], "row " + i + " is the same delegate")
            verify(after[1].on)
        }

        function test_a_min_being_typed_keeps_the_focus_as_another_row_changes() {
            const field = typeInto(rows()[1], "min", "25")
            filters.setProperty(0, "enabled", false)
            filters.setProperty(0, "sectionDetail", "0 of 1")
            verify(field.activeFocus, "still typing")
            compare(field.text, "25")
        }

        function test_tab_from_a_min_to_its_max_keeps_the_focus_as_its_row_changes() {
            applyBounds.enabled = true
            const row = rows()[1]
            typeInto(row, "min", "25")
            keyClick(Qt.Key_Tab)
            verify(row.on, "the edit came back")
            compare(findChild(row, "minField").text, "25")
            verify(findChild(row, "maxField").activeFocus, "focus moved on to the max")
        }

        function test_a_section_header_shows_its_detail() {
            const mods = sectionHeader("Mods")
            compare(mods.detail, "0 of 2")
            filters.setProperty(1, "sectionDetail", "1 of 2")
            compare(mods.detail, "1 of 2")
        }

        function test_a_group_folds_away_with_its_header_kept() {
            const mods = sectionHeader("Mods")
            mouseClick(mods)
            compare(visibleRows().length, 1, "only the totals' row is left")
            verify(mods.visible, "the heading stays, to unfold it again")
            mouseClick(mods)
            compare(visibleRows().length, 3)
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
            show(sampleSpec, sampleRows)
            compare(visibleRows().length, 0)
        }

        function test_folded_with_no_filters_shows_nothing() {
            mouseClick(findChild(editor, "foldButton"))
            show(sampleSpec, [])
            verify(!editor.visible, "no gap where the filters would be")
        }

        function test_the_base_option_shows_what_is_searched_and_asks_to_switch() {
            const base = findChild(editor, "baseOption")
            compare(base.text, "Any Boots")
            compare(base.ToolTip.text, "Click for Slink Boots only")
            mouseMove(base)
            tryVerify(() => base.ToolTip.visible)
            mouseClick(base)
            compare(baseToggled.count, 1)
            editSpec(spec => spec.use_base = true)
            compare(base.text, "Base: Slink Boots")
            compare(base.ToolTip.text, "Click for any Boots")
            verify(base.on)
        }

        function test_every_rows_tag_column_is_as_wide_as_the_widest_tag() {
            const [total, speed, cold] = rows()
            const tag = row => findChild(row, "filterTag")
            verify(tag(cold).implicitWidth > tag(speed).implicitWidth, "Fractured is wider than T1")
            for (const row of [total, speed, cold]) {
                verify(row.tagWidth >= tag(cold).implicitWidth, row.filter.label)
                compare(findChild(row, "filterName").width, findChild(cold, "filterName").width, row.filter.label)
            }
        }

        function test_rows_without_tags_have_no_tag_column() {
            show(sampleSpec, sampleRows.map(row => Object.assign({}, row, { tag: "" })))
            for (const row of rows()) {
                compare(row.tagWidth, 0)
                verify(!findChild(row, "filterTag").visible)
            }
        }

        function test_sellers_show_the_status_searched_and_ask_to_switch() {
            const option = findChild(editor, "sellersOption")
            compare(option.text, "Sellers: instant buyout")
            mouseClick(option)
            compare(sellers.count, 1)
            editSpec(spec => spec.status = "any")
            compare(option.text, "Sellers: any")
            show(withSpec(spec => spec.status = "available"), sampleRows)
            compare(option.text, "Sellers: instant buyout and in person")
        }

        function test_options_too_long_for_the_editor_are_cut_short() {
            root.editorWidth = 150
            show(withSpec(spec => spec.status = "available"), sampleRows)
            for (const name of ["baseOption", "corruptedOption", "unidentifiedOption", "rarityOption", "sellersOption"]) {
                const option = findChild(editor, name)
                tryVerify(() => option.mapToItem(editor, option.width, 0).x <= editor.width, 1000, name)
            }
        }

        function test_corrupted_shows_the_state_searched_and_asks_for_the_next() {
            const option = findChild(editor, "corruptedOption")
            compare(option.text, "Corrupted: any")
            mouseClick(option)
            compare(corrupted.count, 1)
            editSpec(spec => spec.search_corrupted = "no")
            compare(option.text, "Corrupted: no")
        }

        function test_unidentified_sits_right_after_corrupted() {
            const options = findChild(editor, "corruptedOption").parent.children.filter(option => option.visible)
            compare(options.map(option => option.objectName).slice(0, 2), ["corruptedOption", "unidentifiedOption"])
        }

        function test_unidentified_shows_the_state_searched_and_asks_for_the_next() {
            const option = findChild(editor, "unidentifiedOption")
            compare(option.text, "Unidentified: no")
            verify(option.on, "identified items only narrows the search")
            mouseClick(option)
            compare(unidentified.count, 1)
            compare(corrupted.count, 0)
            editSpec(spec => spec.search_unidentified = "any")
            compare(option.text, "Unidentified: any")
            verify(!option.on, "any narrows nothing")
        }

        function test_items_never_unidentified_have_no_unidentified_option() {
            show(withSpec(spec => delete spec.search_unidentified), sampleRows)
            verify(!findChild(editor, "unidentifiedOption").visible, "absent")
            show(withSpec(spec => spec.search_unidentified = null), sampleRows)
            verify(!findChild(editor, "unidentifiedOption").visible, "null")
        }

        function test_rarity_lists_the_rarities_and_asks_for_the_one_picked() {
            const option = findChild(editor, "rarityOption")
            compare(option.text, "Rarity: rare")
            verify(option.on, "narrows the search")
            mouseClick(option)
            const menu = findChild(option, "choices")
            tryVerify(() => menu.opened)
            const items = [...Array(menu.count).keys()].map(i => menu.itemAt(i))
            compare(items.map(item => item.text), ["any", "non-unique", "normal", "magic", "rare", "unique"])
            compare(items.filter(item => item.checked).map(item => item.text), ["rare"])
            mouseClick(items[1])
            compare(rarityChosen.count, 1)
            compare(rarityChosen.signalArguments[0][0], "non-unique")
            tryVerify(() => !menu.visible)
            editSpec(spec => spec.search_rarity = "any")
            compare(option.text, "Rarity: any")
            verify(!option.on, "any narrows nothing")
        }

        function test_items_sold_by_name_have_no_rarity_to_pick() {
            show(withSpec(spec => spec.search_rarity = null), sampleRows)
            verify(!findChild(editor, "rarityOption").visible)
        }
    }
}

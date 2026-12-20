import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtTest
import "../../qml"

// The overlay's filter rows, driven the way a player does: clicks on the row, clicks into the
// min/max fields, typing, Enter, hovering. Each test checks what the row reports (toggled,
// boundEdited) or shows; what that does to the search is the overlay's business.
Item {
    id: root
    width: 420
    height: 220

    // Flips `on` when toggled, as the overlay's spec does.
    component TestRow: FilterRow {
        Layout.fillWidth: true
        on: true
        accent: "steelblue"
        bar: "steelblue"
        faintText: "gray"
        tagPointSize: 8
        tagWidth: 30
        onToggled: on = !on
    }

    ColumnLayout {
        anchors.fill: parent
        TestRow {
            id: life
            filter: ({ label: "+52 to maximum Life", tag: "T2", tooltip: "+52 to maximum Life\nT2 · 50–59",
                       hasMin: true, hasMax: true, min: "46", max: "58", tier: 2 })
        }
        TestRow {
            id: speed
            filter: ({ label: "25% increased Movement Speed", tag: "", tooltip: "25% increased Movement Speed",
                       hasMin: true, hasMax: true, min: "22", max: "28", tier: 0 })
        }
        TestRow {
            id: fractured
            filter: ({ label: "Fractured", tag: "", tooltip: "Fractured", hasMin: false, hasMax: false,
                       min: "", max: "", tier: 0 })
        }
        TestRow {
            id: armour
            filter: ({ label: "Armour: 1043", tag: "", tooltip: "Armour: 1043", hasMin: true, hasMax: false,
                       min: "1043", max: "", tier: 0 })
        }
        TestRow {
            id: longName
            filter: ({ label: "Allies in your Presence have 6% increased Attack Speed and a great deal more besides",
                       tag: "T4", tooltip: "Allies in your Presence have 6% increased Attack Speed and a great deal more besides\nT4 · 5–7",
                       hasMin: true, hasMax: true, min: "5", max: "7", tier: 4 })
        }
    }

    SignalSpy { id: lifeToggled; target: life; signalName: "toggled" }
    SignalSpy { id: lifeBound; target: life; signalName: "boundEdited" }
    SignalSpy { id: speedToggled; target: speed; signalName: "toggled" }
    SignalSpy { id: armourBound; target: armour; signalName: "boundEdited" }

    TestCase {
        name: "FilterRow"
        when: windowShown

        // The stat's text, well clear of the min/max fields.
        function clickRow(row) {
            mouseClick(row, 40, row.height / 2)
        }
        function field(row, bound) {
            return findChild(row, bound + "Field")
        }
        function typeInto(row, bound, keys) {
            mouseClick(field(row, bound))
            keySequence(StandardKey.SelectAll)
            for (const key of keys) keyClick(key)
        }

        // The bound and value of the last boundEdited.
        function lastBound() {
            const args = lifeBound.signalArguments[lifeBound.count - 1]
            return [args[0], args[1]]
        }

        function init() {
            for (const row of [life, speed, fractured, armour, longName]) {
                row.on = true
                field(row, "min").text = row.filter.min
                field(row, "max").text = row.filter.max
            }
            root.forceActiveFocus()
            for (const spy of [lifeToggled, lifeBound, speedToggled, armourBound]) spy.clear()
        }

        function test_each_click_toggles() {
            clickRow(life)
            compare(life.on, false, "the first click turns it off")
            clickRow(life)
            compare(life.on, true, "the second turns it back on")
            clickRow(life)
            clickRow(life)
            compare(lifeToggled.count, 4, "every click toggles, however many there are")
            compare(lifeBound.count, 0)
        }

        function test_click_on_a_field_does_not_toggle() {
            mouseClick(field(life, "min"))
            mouseClick(field(life, "max"))
            compare(lifeToggled.count, 0)
            compare(life.on, true)
        }

        function test_click_while_typing_applies_the_bound() {
            typeInto(life, "min", [Qt.Key_5, Qt.Key_0])
            clickRow(life)
            compare(lifeBound.count, 1, "the click ends the edit")
            compare(lastBound(), ["min", 50])
            compare(lifeToggled.count, 0, "and doesn't switch off the row the bound is for")
            clickRow(life)
            compare(lifeToggled.count, 1, "the next click toggles as usual")
            compare(life.on, false)
        }

        function test_click_after_enter_toggles() {
            typeInto(life, "max", [Qt.Key_6, Qt.Key_0, Qt.Key_Return])
            compare(lastBound(), ["max", 60])
            clickRow(life)
            compare(lifeToggled.count, 1, "Enter ended the edit, so one click is enough")
            compare(life.on, false)
        }

        function test_typing_in_one_row_and_clicking_another() {
            typeInto(life, "min", [Qt.Key_4, Qt.Key_8])
            clickRow(speed)
            compare(lastBound(), ["min", 48], "the first row keeps its new bound")
            compare(lifeToggled.count, 0)
            compare(speedToggled.count, 1, "and the clicked row toggles")
            compare(speed.on, false)
        }

        function test_cleared_bound_is_reported_as_none() {
            typeInto(life, "min", [Qt.Key_Backspace])
            clickRow(life)
            compare(lastBound(), ["min", null])
            compare(lifeToggled.count, 0)
        }

        function test_bound_value_data() {
            return [
                { tag: "empty", text: "", value: null },
                { tag: "whole", text: "46", value: 46 },
                { tag: "point", text: "1.5", value: 1.5 },
                { tag: "comma", text: "1,5", value: 1.5 },
                { tag: "leading separator", text: ",5", value: 0.5 },
                { tag: "trailing separator", text: "5.", value: 5 },
                { tag: "negative", text: "-0,5", value: -0.5 },
            ]
        }
        function test_bound_value(data) {
            compare(life.boundValue(data.text), data.value)
        }

        function test_comma_or_point_as_decimal_separator() {
            typeInto(life, "min", [Qt.Key_1, Qt.Key_Comma, Qt.Key_5, Qt.Key_Return])
            compare(lastBound(), ["min", 1.5], "a comma, as Swedish or German settings type it")
            typeInto(life, "max", [Qt.Key_2, Qt.Key_Period, Qt.Key_5, Qt.Key_Return])
            compare(lastBound(), ["max", 2.5])
        }

        function test_negative_bound() {
            typeInto(life, "max", [Qt.Key_Minus, Qt.Key_1, Qt.Key_0, Qt.Key_Return])
            compare(lastBound(), ["max", -10], "reduced stats roll below zero")
        }

        function test_half_typed_number_is_not_a_bound() {
            for (const keys of [[Qt.Key_Minus], [Qt.Key_Comma], [Qt.Key_Minus, Qt.Key_Period]]) {
                typeInto(life, "min", keys)
                clickRow(life)
            }
            compare(lifeBound.count, 0, "nothing to search for yet")
        }

        function test_field_takes_only_numbers() {
            typeInto(life, "min", [Qt.Key_4, Qt.Key_A, Qt.Key_Space, Qt.Key_2])
            compare(field(life, "min").text, "42")
        }

        function test_yes_no_filter_toggles_where_the_fields_would_be() {
            verify(!field(fractured, "min").enabled)
            mouseClick(field(fractured, "max"))
            compare(fractured.on, false, "a yes/no filter has no fields to catch the click")
        }

        function test_an_at_least_row_has_a_min_and_no_max() {
            verify(field(armour, "min").visible && field(armour, "min").enabled)
            verify(!field(armour, "max").enabled, "nothing to type a maximum into")
            compare(field(armour, "min").x, field(life, "min").x, "the min stays in the min column")
            typeInto(armour, "min", [Qt.Key_1, Qt.Key_2, Qt.Key_0, Qt.Key_0, Qt.Key_Return])
            const args = armourBound.signalArguments[0]
            compare([args[0], args[1]], ["min", 1200])
            mouseClick(field(armour, "max"))
            compare(armour.on, false, "a click where the max would be toggles the row")
        }

        function test_every_row_is_one_line() {
            compare(longName.height, speed.height, "a long name is cut short rather than wrapped")
            const name = findChild(longName, "filterName")
            verify(name.truncated, "and ends in an ellipsis")
        }

        function test_names_cut_off_at_the_same_place_with_or_without_a_tag() {
            compare(findChild(life, "filterName").width, findChild(speed, "filterName").width)
            compare(findChild(life, "filterTag").text, "T2")
        }

        function test_hovering_a_row_shows_its_whole_name_and_details() {
            verify(!longName.ToolTip.visible)
            mouseMove(longName, 40, longName.height / 2)
            tryVerify(() => longName.ToolTip.visible)
            compare(longName.ToolTip.text, longName.filter.tooltip)
            mouseMove(root, root.width - 1, root.height - 1)
            tryVerify(() => !longName.ToolTip.visible)
        }
    }
}

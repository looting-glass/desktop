import QtQuick
import QtQuick.Layouts
import QtTest
import "../../qml"

// The overlay's filter rows, driven the way a player does: clicks on the row, clicks into the
// min/max fields, typing, Enter. Each test checks what the row reports (toggled, boundEdited);
// what that does to the search is the overlay's business.
Item {
    id: root
    width: 420
    height: 120

    // Flips `on` when toggled, as the overlay's spec does.
    component TestRow: FilterRow {
        Layout.fillWidth: true
        on: true
        accent: "steelblue"
        bar: "steelblue"
        faintText: "gray"
        onToggled: on = !on
    }

    ColumnLayout {
        anchors.fill: parent
        TestRow {
            id: life
            filter: ({ id: "explicit.stat_3299347043", label: "+52 to maximum Life", tag: "explicit",
                       min: 46, max: 58, tier: 2, range: "50–59" })
        }
        TestRow {
            id: speed
            filter: ({ id: "explicit.stat_2250533757", label: "25% increased Movement Speed",
                       tag: "explicit", min: 22, max: 28 })
        }
        TestRow {
            id: fractured
            filter: ({ id: "flag:fractured", label: "Fractured", tag: "property",
                       min: null, max: null })
        }
    }

    SignalSpy { id: lifeToggled; target: life; signalName: "toggled" }
    SignalSpy { id: lifeBound; target: life; signalName: "boundEdited" }
    SignalSpy { id: speedToggled; target: speed; signalName: "toggled" }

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
            for (const row of [life, speed, fractured]) {
                row.on = true
                field(row, "min").text = row.filter.min != null ? row.filter.min : ""
                field(row, "max").text = row.filter.max != null ? row.filter.max : ""
            }
            root.forceActiveFocus()
            for (const spy of [lifeToggled, lifeBound, speedToggled]) spy.clear()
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
    }
}

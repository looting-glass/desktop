// Bound: BoundField below uses the row's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// One search filter in the overlay's list, on one line: its stat, cut short where it doesn't fit,
// a tag (tier or mod kind) in a column as wide on every row, and the bounds its comparison offers.
// Hovering it shows the whole stat with its kind, tier and roll range. Clicking the row switches
// the filter on or off; typing a bound reports it with boundEdited (a number, or null for none),
// and the overlay decides what that does to the filter.
ToggleRow {
    id: row
    // The filter's row of the spec's filters, with its roles: label, tag, tooltip, comparison
    // ("atLeast", "range" or "presence"), min and max (the fields' text) and tier (0 for none):
    // `FilterRow` in Rust.
    required property var filter
    required property color faintText
    // The tag column's width and text size, the same for every row so the names all end in one
    // place.
    required property real tagWidth
    required property real tagPointSize
    signal boundEdited(string bound, var value)

    label: row.filter.label
    implicitHeight: content.implicitHeight + 8
    ToolTip.visible: hovered
    ToolTip.delay: 500
    ToolTip.text: row.filter.tooltip

    // A bound field's text as a bound: empty is none, and a comma counts as the decimal point
    // ("1,5" is 1.5), whatever the system's locale.
    function boundValue(text) {
        return text === "" ? null : Number(text.replace(",", "."))
    }

    component BoundField: TextField {
        required property string bound
        // The filter's comparison has this bound. A field it doesn't have is hidden but keeps
        // its place, so the min and max columns line up from row to row.
        required property bool offered
        objectName: bound + "Field"
        Layout.preferredWidth: TextScale.pixels(54)
        placeholderText: bound
        opacity: offered ? 1 : 0
        enabled: offered
        horizontalAlignment: Text.AlignHCenter
        text: row.filter[bound]
        // A number or nothing: empty ends the edit like a number does, so clearing a bound
        // applies, while a lone "-" or "," is still being typed.
        validator: RegularExpressionValidator { regularExpression: /(-?(\d+([.,]\d*)?|[.,]\d+))?/ }
        onEditingFinished: row.boundEdited(bound, row.boundValue(text))
        // Enter ends the edit, so the next click on the row toggles it straight away.
        onAccepted: row.forceActiveFocus()
    }

    RowLayout {
        id: content
        // Inset so the text clears the bar and the min/max fields don't touch the highlighted
        // row's edge.
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter
                  leftMargin: 14; rightMargin: 6 }
        spacing: 4
        Label {
            objectName: "filterName"
            text: row.filter.label
            // A stat written over several lines shows its first, the rest in the tooltip.
            maximumLineCount: 1
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        // A top-tier roll is highlighted.
        Label {
            objectName: "filterTag"
            visible: row.tagWidth > 0
            text: row.filter.tag
            font.pointSize: row.tagPointSize
            font.bold: row.filter.tier === 1
            color: row.filter.tier === 1 ? row.accent : row.faintText
            Layout.preferredWidth: row.tagWidth
        }
        BoundField { bound: "min"; offered: row.filter.comparison !== "presence" }
        BoundField { bound: "max"; offered: row.filter.comparison === "range" }
    }
}

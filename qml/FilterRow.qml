// Bound: BoundField below uses the row's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// One search filter in the overlay's list: its stat, tag, tier and roll range, and the min and
// max to search for. Clicking the row switches the filter on or off; typing a bound reports it
// with boundEdited (a number, or null for none), and the overlay decides what that does to the
// filter.
ToggleRow {
    id: row
    // The filter's row of the spec's filters, with its roles: id, label, tag, min and max (the
    // fields' text), tier (0 for none) and range (`FilterRow` in Rust).
    required property var filter
    required property color faintText
    signal boundEdited(string bound, var value)

    // Yes/no filters (influences, fractured, …) have no value to bound.
    readonly property bool valued: !(filter.id.startsWith("flag:") || filter.tag === "influence")

    label: row.filter.label
    implicitHeight: content.implicitHeight + 8

    // A bound field's text as a bound: empty is none, and a comma counts as the decimal point
    // ("1,5" is 1.5), whatever the system's locale.
    function boundValue(text) {
        return text === "" ? null : Number(text.replace(",", "."))
    }

    component BoundField: TextField {
        required property string bound
        objectName: bound + "Field"
        Layout.preferredWidth: TextScale.pixels(54)
        placeholderText: bound
        // Keep the column aligned, but show nothing for yes/no filters.
        opacity: row.valued ? 1 : 0
        enabled: row.valued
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
        ColumnLayout {
            spacing: 0
            Layout.fillWidth: true
            Label {
                text: row.filter.label
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            RowLayout {
                visible: row.filter.tag !== "pseudo"
                spacing: 0
                Label {
                    text: row.filter.tag
                    font.pointSize: TextScale.points(7)
                    font.capitalization: Font.AllUppercase
                    color: row.faintText
                }
                // Advanced item text: tier and roll range, top tier highlighted.
                Label {
                    visible: row.filter.tier > 0
                    text: " · T" + row.filter.tier
                    font.pointSize: TextScale.points(7)
                    font.bold: row.filter.tier === 1
                    color: row.filter.tier === 1 ? row.accent : row.faintText
                }
                Label {
                    visible: row.filter.range !== ""
                    text: " · " + row.filter.range
                    font.pointSize: TextScale.points(7)
                    color: row.faintText
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }
        }
        BoundField { bound: "min" }
        BoundField { bound: "max" }
    }
}

// Bound: the rows read the table's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Effects
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// The listings a search found, cheapest first: price, item level, how long ago it was listed and
// the seller. Stale listings (over a week old, in a search that takes in-person sellers) are
// faint, and left out of the suggested price. Each row is a button that opens its item in the
// pane beside the listings (listingClicked); the open one is lit in the accent colour.
ColumnLayout {
    id: table
    // The window's AppTheme, for the faded and warning colours.
    required property var appTheme
    // A list model of listings with the roles price, ilvl (0 for none), age, seller, stale and
    // corrupted: `Listings` (src/listings_model.rs) in the overlay.
    required property var listings
    // A search has finished: with no listings, say so.
    property bool searched: false
    // Blur the sellers' account names, for screenshots.
    property bool blurSellers: false
    // The row whose item the pane shows; -1 for none.
    property int openRow: -1
    signal listingClicked(int row)
    // As the filter rows': the text clears the open row's bar.
    readonly property int rowInset: 14
    readonly property int chevronSize: 16
    visible: listings.count > 0 || searched
    spacing: 6

    // The rows carry no button look, so say once what clicking them does.
    Label {
        visible: table.listings.count > 0
        text: "Click a listing to see its item."
        font.pointSize: TextScale.points(8)
        color: table.appTheme.faintText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    RowLayout {
        visible: table.listings.count > 0
        Layout.fillWidth: true
        // In line with the rows' text.
        Layout.leftMargin: table.rowInset
        Label { text: "Price"; font.bold: true; Layout.preferredWidth: TextScale.pixels(120) }
        Label { text: "iLvl"; font.bold: true; Layout.preferredWidth: TextScale.pixels(36) }
        Label { text: "Listed"; font.bold: true; Layout.preferredWidth: TextScale.pixels(56) }
        Label { text: "Seller"; font.bold: true; Layout.fillWidth: true }
        // Over the rows' chevrons.
        Item { Layout.preferredWidth: table.chevronSize }
    }
    // Give row `row` the keyboard focus, if there is one.
    function focusRow(row) {
        rows.itemAt(row)?.forceActiveFocus(Qt.OtherFocusReason)
    }

    Repeater {
        id: rows
        model: table.listings
        delegate: AbstractButton {
            id: listingRow
            objectName: "listingRow"
            required property int index
            required property string price
            required property int ilvl
            required property string age
            required property string seller
            required property bool stale
            required property bool corrupted
            readonly property bool open: index === table.openRow
            readonly property color textColor: stale ? table.appTheme.faintText : table.palette.windowText
            Layout.fillWidth: true
            implicitHeight: cells.implicitHeight + 6
            focusPolicy: Qt.StrongFocus
            leftPadding: table.rowInset
            rightPadding: 4
            Accessible.name: [price, age !== "" ? "listed " + age + " ago" : ""].filter(part => part).join(", ")
            onClicked: table.listingClicked(index)
            // Enter opens it as a click does; Space already does, once the row claims it from the
            // overlay's Space shortcut, which would hide the overlay instead.
            Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Space
            Keys.onReturnPressed: table.listingClicked(index)
            Keys.onEnterPressed: table.listingClicked(index)
            // The window's one shared tooltip, rather than one per row.
            ToolTip.visible: stale && hovered
            ToolTip.text: "Listed over a week ago, so it's left out of the suggested price"
            // Zebra stripes from the text colour: alternateBase is unusable on Windows.
            background: Rectangle {
                color: listingRow.index % 2 ? Colors.fade(table.palette.windowText, 0.05) : "transparent"
                AccentTint {
                    anchors.fill: parent
                    accent: table.palette.highlight
                    bar: table.appTheme.selectionBar
                    active: listingRow.open
                    hovered: listingRow.hovered || listingRow.visualFocus
                }
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            contentItem: RowLayout {
                id: cells
                Label { text: listingRow.price; color: listingRow.textColor; font.bold: !listingRow.stale; Layout.preferredWidth: TextScale.pixels(120); elide: Text.ElideRight }
                Label { text: listingRow.ilvl ? listingRow.ilvl : "—"; color: listingRow.textColor; Layout.preferredWidth: TextScale.pixels(36) }
                Label { text: listingRow.age; color: listingRow.stale ? table.appTheme.faintText : table.appTheme.secondaryText; Layout.preferredWidth: TextScale.pixels(56) }
                Label {
                    text: listingRow.seller
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                    color: listingRow.corrupted ? table.appTheme.danger : table.appTheme.faintText
                    // Blurred until no letter can be made out (a lighter blur still showed some
                    // for README screenshots).
                    layer.enabled: table.blurSellers
                    layer.effect: MultiEffect { blurEnabled: true; blurMax: 40; blur: 1.0 }
                }
                IconImage {
                    sourceSize: Qt.size(table.chevronSize, table.chevronSize)
                    color: listingRow.open ? table.palette.highlight : table.appTheme.faintText
                    source: "image://bundled/qml/icons/chevron-right.svg"
                }
            }
        }
    }
    Label {
        visible: table.searched && table.listings.count === 0
        text: "No listings found — try disabling some filters."
        color: table.appTheme.secondaryText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
}

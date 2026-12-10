import QtQuick
import QtQuick.Controls
import QtQuick.Effects
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// The listings a search found, cheapest first: price, item level, how long ago it was listed and
// the seller. Stale listings (over a week old, in a search that takes in-person sellers) are
// faint, and left out of the suggested price.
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
    visible: listings.count > 0 || searched
    spacing: 6

    RowLayout {
        visible: table.listings.count > 0
        Layout.fillWidth: true
        Label { text: "Price"; font.bold: true; Layout.preferredWidth: TextScale.pixels(120) }
        Label { text: "iLvl"; font.bold: true; Layout.preferredWidth: TextScale.pixels(36) }
        Label { text: "Listed"; font.bold: true; Layout.preferredWidth: TextScale.pixels(56) }
        Label { text: "Seller"; font.bold: true; Layout.fillWidth: true }
    }
    Repeater {
        model: table.listings
        delegate: Rectangle {
            id: listingRow
            required property int index
            required property string price
            required property int ilvl
            required property string age
            required property string seller
            required property bool stale
            required property bool corrupted
            readonly property color textColor: stale ? table.appTheme.faintText : table.palette.windowText
            Layout.fillWidth: true
            implicitHeight: cells.implicitHeight + 6
            // Zebra stripes from the text colour: alternateBase is unusable on Windows.
            color: index % 2 ? Colors.fade(table.palette.windowText, 0.05) : "transparent"
            HoverHandler { id: rowHover; enabled: listingRow.stale }
            // The window's one shared tooltip, rather than one per row.
            ToolTip.visible: rowHover.hovered
            ToolTip.text: "Listed over a week ago, so it's left out of the suggested price"
            RowLayout {
                id: cells
                anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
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

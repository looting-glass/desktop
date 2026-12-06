import QtQuick
import QtQuick.Controls
import QtQuick.Effects
import QtQuick.Layouts
import "textScale.js" as TextScale

// The listings a search found, cheapest first: price, item level, how long ago it was listed and
// the seller. Listings over a week old are faint, and left out of the suggested price.
ColumnLayout {
    id: table
    // The window's AppTheme, for the faded and warning colours.
    required property var appTheme
    // `trade::Listing`s: [{ price, ilvl, age, seller, stale, corrupted }].
    property var listings: []
    // A search has finished: with no listings, say so.
    property bool searched: false
    // Blur the sellers' account names, for screenshots.
    property bool blurSellers: false
    visible: listings.length > 0 || searched
    spacing: 6

    RowLayout {
        visible: table.listings.length > 0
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
            required property var modelData
            required property int index
            readonly property color textColor: modelData.stale ? table.appTheme.faintText : table.palette.windowText
            Layout.fillWidth: true
            implicitHeight: cells.implicitHeight + 6
            // Zebra stripes from the text colour: alternateBase is unusable on Windows.
            color: index % 2 ? Qt.rgba(table.palette.windowText.r, table.palette.windowText.g, table.palette.windowText.b, 0.05) : "transparent"
            HoverHandler { id: rowHover; enabled: listingRow.modelData.stale }
            // The window's one shared tooltip, rather than one per row.
            ToolTip.visible: rowHover.hovered
            ToolTip.text: "Listed over a week ago, so it's left out of the suggested price"
            RowLayout {
                id: cells
                anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
                Label { text: listingRow.modelData.price; color: listingRow.textColor; font.bold: !listingRow.modelData.stale; Layout.preferredWidth: TextScale.pixels(120); elide: Text.ElideRight }
                Label { text: listingRow.modelData.ilvl ? listingRow.modelData.ilvl : "—"; color: listingRow.textColor; Layout.preferredWidth: TextScale.pixels(36) }
                Label { text: listingRow.modelData.age; color: listingRow.modelData.stale ? table.appTheme.faintText : table.appTheme.secondaryText; Layout.preferredWidth: TextScale.pixels(56) }
                Label {
                    text: listingRow.modelData.seller
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                    color: listingRow.modelData.corrupted ? table.appTheme.danger : table.appTheme.faintText
                    // Blurred until no letter can be made out (a lighter blur still showed some
                    // for README screenshots).
                    layer.enabled: table.blurSellers
                    layer.effect: MultiEffect { blurEnabled: true; blurMax: 40; blur: 1.0 }
                }
            }
        }
    }
    Label {
        visible: table.searched && table.listings.length === 0
        text: "No listings found — try disabling some filters."
        color: table.appTheme.secondaryText
    }
}

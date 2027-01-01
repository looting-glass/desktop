import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "listingStatus.js" as ListingStatus

// Settings → Trade: what a price check searches for, and the contact sent to GGG. Edits stay here
// until Settings saves them: load() takes the config, store() writes the page's settings into it.
FormPage {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Trade"
    readonly property url navIcon: "image://bundled/qml/icons/nav-trade.svg"
    // The window's AppTheme, for the note's colour.
    required property var appTheme
    // The tolerance as it's set here, and how far Widen spreads at it, which Settings asks Rust
    // (`trade::widened_tolerance`).
    readonly property alias statTolerance: tolerance.value
    property int widenedTolerance

    function load(cfg) {
        status.currentIndex = Math.max(0, ListingStatus.names.indexOf(cfg.trade.status))
        tolerance.value = cfg.trade.stat_tolerance
        minFromTier.checked = cfg.trade.min_from_tier
        minOnly.checked = cfg.trade.min_only
        autoSearch.checked = cfg.trade.auto_search
        results.value = cfg.trade.max_results
        contact.text = cfg.contact
    }

    function store(cfg) {
        cfg.trade.status = ListingStatus.names[status.currentIndex]
        cfg.trade.stat_tolerance = tolerance.value
        cfg.trade.min_from_tier = minFromTier.checked
        cfg.trade.min_only = minOnly.checked
        cfg.trade.auto_search = autoSearch.checked
        cfg.trade.max_results = results.value
        cfg.contact = contact.text
    }

    FormLabel { text: "Listing status:" }
    ComboBox {
        id: status
        objectName: "listingStatus"
        model: ListingStatus.names.map(ListingStatus.title)
        Layout.preferredWidth: page.fieldWidth
    }
    FormLabel { text: "Stat tolerance (%):" }
    SpinBox {
        id: tolerance
        objectName: "statTolerance"
        from: 0; to: 50
    }
    Item { implicitWidth: 1 }
    Label {
        objectName: "widenNote"
        text: "Widen, beside Search in the overlay, doubles it when too few listings show: "
              + tolerance.value + "% becomes " + page.widenedTolerance + "%."
        color: page.appTheme.secondaryText
        wrapMode: Text.Wrap
        Layout.preferredWidth: page.fieldWidth
    }
    Item { implicitWidth: 1 }
    LgCheckBox {
        id: minFromTier
        objectName: "minFromTier"
        text: "Use the bottom of the mod's tier instead (Ctrl+Alt+C)"
    }
    Item { implicitWidth: 1 }
    LgCheckBox {
        id: minOnly
        objectName: "minOnly"
        text: "Leave the max empty (listings can roll far better than yours)"
    }
    FormLabel { text: "Listings shown:" }
    SpinBox {
        id: results
        objectName: "listingsShown"
        from: 1; to: 20
    }
    FormLabel { text: "Price check:" }
    LgCheckBox {
        id: autoSearch
        text: "Search the trade site automatically"
    }
    FormLabel { text: "Contact (User-Agent):" }
    TextField {
        id: contact
        placeholderText: "Optional, e.g. forum name"
        Layout.preferredWidth: page.fieldWidth
    }
}

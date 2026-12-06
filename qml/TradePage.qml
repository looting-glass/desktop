import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// Settings → Trade: what a price check searches for, and the contact sent to GGG. Edits stay here
// until Settings saves them: load() takes the config, store() writes the page's settings into it.
FormPage {
    // In the Settings sidebar.
    readonly property string title: "Trade"
    readonly property string navIcon: "nav-trade"
    readonly property var statuses: ["online", "any", "securable"]

    function load(cfg) {
        status.currentIndex = Math.max(0, statuses.indexOf(cfg.trade.status))
        tolerance.value = cfg.trade.stat_tolerance
        minFromTier.checked = cfg.trade.min_from_tier
        results.value = cfg.trade.max_results
        contact.text = cfg.contact
    }

    function store(cfg) {
        cfg.trade.status = statuses[status.currentIndex]
        cfg.trade.stat_tolerance = tolerance.value
        cfg.trade.min_from_tier = minFromTier.checked
        cfg.trade.max_results = results.value
        cfg.contact = contact.text
    }

    FormLabel { text: "Listing status:" }
    ComboBox {
        id: status
        model: ["Online", "Any", "Instant buyout (PoE 2)"]
    }
    FormLabel { text: "Stat tolerance (%):" }
    SpinBox {
        id: tolerance
        from: 0; to: 50
    }
    Item { implicitWidth: 1 }
    LgCheckBox {
        id: minFromTier
        text: "Use the bottom of the mod's tier instead (Ctrl+Alt+C)"
    }
    FormLabel { text: "Listings shown:" }
    SpinBox {
        id: results
        from: 1; to: 20
    }
    FormLabel { text: "Contact (User-Agent):" }
    TextField {
        id: contact
        placeholderText: "Optional, e.g. forum name"
        Layout.preferredWidth: TextScale.pixels(260)
    }
}

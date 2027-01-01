import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Under the filters: what the check is doing, Widen and Search, then the price to list at beside
// the buttons that open the item's pages. They stay on screen from one check to the next: hiding and
// showing their buttons would repaint them with a new palette (see ResultButton).
ColumnLayout {
    id: actions
    // The window's AppTheme, for the icon set and the faded colours.
    required property var appTheme
    // What's going on, such as "Searching…" or "Matched: 13".
    property string status
    // A copy or search is running.
    property bool busy
    // The listings on screen aren't for the filters as they are: the filters were edited since,
    // or nothing was searched yet.
    property bool searchDue
    // What to list the item at (`suggest.rs`), or why there's no price.
    property string suggestion
    // The item's info page (poedb or the wiki) and its trade search.
    property string infoLabel
    property string infoUrl
    property string tradeUrl
    // The spec's single values (`SpecValues` in src/overlay_view.rs) Widen reads: can_widen,
    // widened, stat_tolerance and widened_tolerance. Null before a check.
    property var spec: null
    signal searchClicked()
    signal widenToggled()
    spacing: 6

    // The status takes the room the buttons leave and is cut short rather than widening the card,
    // which would shift every row while a search runs.
    RowLayout {
        Layout.fillWidth: true
        Label {
            objectName: "checkStatus"
            text: actions.status
            color: actions.appTheme.secondaryText
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        BusyIndicator { visible: actions.busy; running: visible; implicitWidth: 24; implicitHeight: 24 }
        // Beside Search, where you look when a search finds too few listings. Like any edit of the
        // filters, it doesn't search by itself.
        SearchOption {
            objectName: "widenOption"
            visible: !!actions.spec && actions.spec.can_widen
            text: "Widen"
            on: !!actions.spec && actions.spec.widened
            accent: actions.palette.highlight
            bar: actions.appTheme.selectionBar
            faintText: actions.appTheme.faintText
            ToolTip.visible: hovered
            ToolTip.delay: 500
            ToolTip.text: {
                if (!actions.spec) return ""
                const wider = actions.spec.widened_tolerance
                return actions.spec.widened ? "Back to the " + actions.spec.stat_tolerance + "% in Settings"
                    : "Search " + wider + "% either side of each roll, and " + wider + "% below defences and weapon stats"
            }
            onToggled: actions.widenToggled()
        }
        Button {
            objectName: "searchButton"
            text: "Search"
            icon.name: actions.appTheme.desktopIcons ? "view-refresh" : ""
            icon.color: actions.appTheme.iconTint
            icon.source: actions.appTheme.iconSource("qml/icons/refresh.svg")
            // Lit while a search is due.
            highlighted: actions.searchDue
            // Takes the focus when pressed (unlike the buttons around it), so a min or max still
            // being typed is applied before the search goes out. Stays enabled while a search
            // runs, for the same reason as ResultButton; the spinner and "Searching…" beside it
            // show that it's busy, and the overlay sends a press meanwhile once the running search
            // is done.
            onClicked: actions.searchClicked()
        }
    }
    // The suggestion takes the room the links leave, so it costs the listings no line of its own,
    // and is cut short where it doesn't fit, whole in its tooltip.
    RowLayout {
        Layout.fillWidth: true
        Label {
            objectName: "suggestion"
            text: actions.suggestion
            elide: Text.ElideRight
            Layout.fillWidth: true
            ToolTip.visible: truncated && suggestionHover.hovered
            ToolTip.delay: 500
            ToolTip.text: text
            HoverHandler { id: suggestionHover }
        }
        LinkButton { appTheme: actions.appTheme; label: actions.infoLabel; url: actions.infoUrl }
        LinkButton { objectName: "tradeButton"; appTheme: actions.appTheme; label: "Trade"; url: actions.tradeUrl }
    }
}

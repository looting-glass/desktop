import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Under the filters: what the check is doing, Search, the price to list at, and the buttons that
// copy the price note or open the item's pages. They stay on screen from one check to the next:
// hiding and showing their buttons would repaint them with a new palette (see ResultButton).
ColumnLayout {
    id: actions
    // The window's AppTheme, for the icon set and the faded colours.
    required property var appTheme
    // What's going on, such as "Searching…" or "Matched: 13".
    property string status
    // A copy or search is running.
    property bool busy
    // The filters were edited since the listings on screen were found.
    property bool filtersChanged
    // What to list the item at (`suggest.rs`), and the note that lists it there.
    property string suggestion
    property string priceNote
    // The item's info page (poedb or the wiki) and its trade search.
    property string infoLabel
    property string infoUrl
    property string tradeUrl
    signal searchClicked()
    spacing: 6

    // The status takes the room the buttons leave and is cut short rather than widening the card,
    // which would shift every row while a search runs.
    RowLayout {
        Layout.fillWidth: true
        Label {
            text: actions.status
            color: actions.appTheme.secondaryText
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        BusyIndicator { visible: actions.busy; running: visible; implicitWidth: 24; implicitHeight: 24 }
        Button {
            objectName: "searchButton"
            text: "Search"
            icon.name: actions.appTheme.desktopIcons ? "view-refresh" : ""
            icon.color: actions.appTheme.iconTint
            icon.source: actions.appTheme.iconSource("qml/icons/refresh.svg")
            // Lit while the listings are for older filters.
            highlighted: actions.filtersChanged
            // Takes the focus when pressed (unlike the buttons around it), so a min or max still
            // being typed is applied before the search goes out. Stays enabled while a search
            // runs, for the same reason as ResultButton; the spinner and "Searching…" beside it
            // show that it's busy, and the overlay sends a press meanwhile once the running search
            // is done.
            onClicked: actions.searchClicked()
        }
    }
    // Kept in the layout while empty, so the buttons below don't move when it arrives.
    Label {
        text: actions.suggestion
        font.bold: actions.priceNote !== ""
        color: actions.priceNote !== "" ? actions.palette.windowText : actions.appTheme.secondaryText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    RowLayout {
        Layout.fillWidth: true
        CopyButton { appTheme: actions.appTheme; label: "Copy price note"; copied: actions.priceNote }
        Item { Layout.fillWidth: true }
        LinkButton { appTheme: actions.appTheme; label: actions.infoLabel; url: actions.infoUrl }
        LinkButton { objectName: "tradeButton"; appTheme: actions.appTheme; label: "Trade"; url: actions.tradeUrl }
    }
}

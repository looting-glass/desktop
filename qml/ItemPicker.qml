import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// Picks an item traded on the Currency Exchange: type to search, or open the list and choose
// with the mouse or the arrow keys and Enter. Each entry shows the item's icon and price.
FocusScope {
    id: picker
    // The picked item ({ id, name, icon, price, change }), or null.
    property var item: null
    property string placeholder: "Search currency"
    // The window's AppTheme, for its text colours.
    required property var appTheme
    property var results: []

    implicitHeight: field.implicitHeight
    implicitWidth: TextScale.pixels(240)

    function search(query) {
        results = Json.parse(Market.search(query), [], "item search")
        list.currentIndex = 0
        popup.open()
    }

    function choose(chosen) {
        item = chosen
        popup.close()
        field.selectAll()
    }

    // The field shows the picked item's name whenever the user isn't typing a search. Set here
    // rather than bound, since typing replaces the text.
    function showPicked() { field.text = item ? item.name : "" }
    onItemChanged: showPicked()

    TextField {
        id: field
        objectName: "searchField"
        anchors.fill: parent
        focus: true
        placeholderText: picker.placeholder
        leftPadding: icon.visible ? icon.width + 12 : padding
        Accessible.name: picker.placeholder
        onActiveFocusChanged: {
            if (activeFocus) {
                selectAll()
                picker.search("")
            } else {
                popup.close()
                picker.showPicked()
            }
        }
        onTextEdited: picker.search(text)
        // A click opens the list even when the field already has the focus: the whole list
        // while it shows the picked item, or what's being typed.
        onPressed: if (activeFocus && !popup.opened) picker.search(text === (picker.item ? picker.item.name : "") ? "" : text)
        Keys.onDownPressed: popup.opened ? list.incrementCurrentIndex() : picker.search("")
        Keys.onUpPressed: list.decrementCurrentIndex()
        Keys.onEscapePressed: {
            popup.close()
            picker.showPicked()
            selectAll()
        }
        onAccepted: if (popup.opened && picker.results.length > 0) picker.choose(picker.results[list.currentIndex])

        ItemIcon {
            id: icon
            source: picker.item ? picker.item.icon : ""
            visible: status === Image.Ready && !popup.opened
            anchors { left: parent.left; leftMargin: 6; verticalCenter: parent.verticalCenter }
        }
    }

    Popup {
        id: popup
        y: field.height + 2
        width: field.width
        // A press in the field (moving the caret) leaves the list open.
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
        // Inside the window, flipping above the field when there's no room below.
        margins: 8
        // Up to six rows, then the list scrolls.
        readonly property real rowHeight: list.count > 0 ? list.contentHeight / list.count : 0
        height: Math.max(Math.min(list.contentHeight, 6 * rowHeight), empty.visible ? empty.implicitHeight : 0)
                + topPadding + bottomPadding
        padding: 2

        Label {
            id: empty
            objectName: "noMatches"
            visible: picker.results.length === 0
            text: Market.busy ? "Loading…" : "No matches"
            color: picker.appTheme.secondaryText
            padding: 8
        }

        ListView {
            id: list
            objectName: "results"
            anchors.fill: parent
            clip: true
            model: picker.results
            highlightMoveDuration: 0
            ScrollBar.vertical: ScrollBar {}

            delegate: ItemDelegate {
                id: row
                required property var modelData
                required property int index
                width: ListView.view.width
                highlighted: ListView.isCurrentItem
                // Taking focus from the field would close the list before the click lands.
                focusPolicy: Qt.NoFocus
                onClicked: picker.choose(modelData)
                Accessible.name: modelData.name + (modelData.price !== "" ? ", " + modelData.price : "")

                contentItem: RowLayout {
                    spacing: 8
                    ItemIcon { source: row.modelData.icon }
                    Label {
                        text: row.modelData.name
                        color: row.highlighted ? palette.highlightedText : palette.windowText
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    Label {
                        text: row.modelData.price
                        color: row.highlighted ? palette.highlightedText : picker.appTheme.secondaryText
                    }
                }
            }
        }
    }
}

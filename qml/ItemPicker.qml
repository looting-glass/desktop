import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass

// Picks an item traded on the Currency Exchange: type to search, or open the list and choose
// with the mouse or the arrow keys and Enter. Each entry shows the item's icon and price, and a
// pin for the window's shortcuts.
FocusScope {
    id: picker
    // The picked item ({ id, name, icon, price, change }), or null.
    property var item: null
    property string placeholder: "Search currency"
    // Ids of the pinned items, for the pins in the list.
    property var pinnedIds: []
    required property var theme
    property var results: []

    implicitHeight: field.implicitHeight
    implicitWidth: 240

    function search(query) {
        results = JSON.parse(Market.search(query))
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
        // Inside the window, flipping above the field when there's no room below.
        margins: 8
        // About six rows, then the list scrolls.
        height: Math.min(Math.max(list.contentHeight, empty.implicitHeight), 6 * 36) + topPadding + bottomPadding
        padding: 2

        Label {
            id: empty
            visible: picker.results.length === 0
            text: Market.busy ? "Loading…" : "No matches"
            color: picker.theme.secondaryText
            padding: 8
        }

        ListView {
            id: list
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
                height: 36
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
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    Label {
                        text: row.modelData.price
                        color: picker.theme.secondaryText
                    }
                    ToolButton {
                        readonly property bool pinned: picker.pinnedIds.indexOf(row.modelData.id) >= 0
                        icon.source: "qrc:/lootingglass/icons/pin.svg"
                        icon.color: pinned ? palette.highlight : picker.theme.secondaryText
                        focusPolicy: Qt.NoFocus
                        Accessible.name: pinned ? "Unpin " + row.modelData.name : "Pin " + row.modelData.name
                        ToolTip.visible: hovered
                        ToolTip.text: pinned ? "Unpin" : "Pin to the top of the window"
                        onClicked: Market.pin(row.modelData.id, !pinned)
                    }
                }
            }
        }
    }
}

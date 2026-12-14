import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// The currency window: pick what you have (and what you want) to see its price and the best
// way to trade it, from GGG's Currency Exchange history; check a route on the bulk exchange.
// Pinned trades sit in a sidebar, one click from filling both fields.
ApplicationWindow {
    id: win
    title: "Looting Glass — Currency"
    // The desktop's font at the text size chosen in Settings, for every control in the window.
    font.pointSize: TextScale.points(10)
    // Sized for the text, at any text size.
    width: TextScale.pixels(700)
    height: TextScale.pixels(520)
    minimumWidth: TextScale.pixels(600)
    minimumHeight: TextScale.pixels(420)
    visible: false
    AppTheme { id: theme; target: win.palette }

    readonly property var conversion: Json.parse(Market.conversion, null, "conversion")
    readonly property bool better: conversion !== null && conversion.better.length > 0
    // Whether the trade of `haveId` into `wantId` (exchange ids) is the one in the fields.
    function inFields(haveId, wantId) {
        return have.item !== null && want.item !== null && have.item.id === haveId && want.item.id === wantId
    }

    // Whether the trade in the fields is pinned, asked again when a field or the pins change: the
    // answer of an invokable isn't a property a binding could follow.
    property bool pinned: false
    function askPinned() {
        pinned = have.item !== null && want.item !== null && Market.isPinned(have.item.id, want.item.id)
    }
    Connections {
        target: Market
        function onPinnedTradesChanged() { win.askPinned() }
    }
    // A field changed: whether it's pinned, and its conversion once typing settles.
    function fieldChanged() {
        askPinned()
        convertSoon()
    }

    // Exchange item `id` as the fields hold it (`market::Item`), or null if it's not traded now.
    function listed(id) { return Json.parse(Market.item(id), null, "item") }

    onVisibleChanged: if (visible) Market.load()

    // The window's content, which is what's pictured (Snapshotter).
    readonly property Item content: page

    // Fills the fields, as if picked: `amount` of `haveItem` into `wantItem` (`market::Item`s).
    function fill(amount, haveItem, wantItem) {
        amountField.text = amount
        have.item = haveItem
        want.item = wantItem
    }

    // A field changed: ask again once typing settles.
    function convertSoon() { convertTimer.restart() }
    Timer {
        id: convertTimer
        interval: 300
        onTriggered: {
            const amount = Number(amountField.text)
            if (have.item && want.item && amount > 0) Market.convert(have.item.id, want.item.id, amount)
            else Market.clear()
        }
    }
    Connections {
        target: Backend
        // Another game or league: its own items, prices and ids, so start over.
        function onGameLabelChanged() {
            have.item = null
            want.item = null
            Market.clear()
            if (win.visible) Market.load()
        }
    }

    Rectangle {
        id: page
        anchors.fill: parent
        color: win.palette.window

        RowLayout {
            anchors.fill: parent
            spacing: 0

            // Pinned trades: one click fills both fields.
            Rectangle {
                color: win.palette.base
                Layout.preferredWidth: TextScale.pixels(210)
                Layout.fillHeight: true

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 4

                    Label { text: "Pinned trades"; font.bold: true; Layout.margins: 4 }
                    Label {
                        objectName: "pinHint"
                        visible: PinnedTrades.count === 0
                        text: "Pick what you have and want, then pin the trade to keep it here."
                        color: theme.secondaryText
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                        Layout.margins: 4
                    }
                    ListView {
                        objectName: "pinList"
                        model: PinnedTrades
                        clip: true
                        spacing: 2
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        ScrollBar.vertical: ScrollBar {}

                        delegate: ItemDelegate {
                            id: pinRow
                            required property string haveId
                            required property string haveName
                            required property string haveIcon
                            required property string wantId
                            required property string wantName
                            required property string wantIcon
                            width: ListView.view.width
                            highlighted: win.inFields(haveId, wantId)
                            readonly property color textColor: highlighted ? win.palette.highlightedText : win.palette.windowText
                            Accessible.name: haveName + " into " + wantName
                            onClicked: {
                                have.item = win.listed(haveId)
                                want.item = win.listed(wantId)
                            }
                            contentItem: RowLayout {
                                spacing: 4
                                ColumnLayout {
                                    spacing: 0
                                    Layout.fillWidth: true
                                    RowLayout {
                                        spacing: 4
                                        ItemIcon { url: pinRow.haveIcon }
                                        Label { text: pinRow.haveName; color: pinRow.textColor; elide: Text.ElideRight; Layout.fillWidth: true }
                                    }
                                    RowLayout {
                                        spacing: 4
                                        ItemIcon { url: pinRow.wantIcon }
                                        Label { text: "→ " + pinRow.wantName; color: pinRow.textColor; elide: Text.ElideRight; Layout.fillWidth: true }
                                    }
                                }
                                ToolButton {
                                    objectName: "unpin"
                                    icon.source: theme.iconSource("qml/icons/close.svg")
                                    icon.color: pinRow.textColor
                                    focusPolicy: Qt.TabFocus
                                    Accessible.name: "Unpin " + pinRow.haveName + " into " + pinRow.wantName
                                    ToolTip.visible: hovered
                                    ToolTip.text: "Unpin"
                                    onClicked: Market.pin(pinRow.haveId, pinRow.wantId, false)
                                }
                            }
                        }
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: 16
                spacing: 8

                RowLayout {
                    Label { text: "Currency"; font.pointSize: TextScale.points(13.5) }
                    Item { Layout.fillWidth: true }
                    Label { text: Backend.gameLabel; color: theme.secondaryText }
                }

                Label { text: "You have"; color: theme.secondaryText }
                RowLayout {
                    spacing: 8
                    Layout.fillWidth: true
                    TextField {
                        id: amountField
                        objectName: "amount"
                        text: "1"
                        // A point for decimals in every locale, as Number() reads it.
                        validator: DoubleValidator { bottom: 0; locale: "C" }
                        horizontalAlignment: Text.AlignRight
                        Layout.preferredWidth: TextScale.pixels(72)
                        Accessible.name: "Amount"
                        onTextEdited: win.convertSoon()
                    }
                    ItemPicker {
                        id: have
                        objectName: "have"
                        placeholder: "Search what you have"
                        appTheme: theme
                        Layout.fillWidth: true
                        onItemChanged: win.fieldChanged()
                    }
                }
                // What poe.ninja says it's worth.
                Label {
                    visible: have.item !== null && have.item.price !== ""
                    text: have.item ? have.item.price + "   " + have.item.change : ""
                    color: theme.secondaryText
                }

                Label { text: "You want"; color: theme.secondaryText }
                RowLayout {
                    spacing: 8
                    Layout.fillWidth: true
                    ItemPicker {
                        id: want
                        objectName: "want"
                        placeholder: "Search what you want"
                        appTheme: theme
                        Layout.fillWidth: true
                        onItemChanged: win.fieldChanged()
                    }
                    Button {
                        objectName: "pinTrade"
                        text: win.pinned ? "Unpin" : "Pin trade"
                        icon.source: theme.iconSource("qml/icons/pin.svg")
                        icon.color: win.pinned ? win.palette.highlight : win.palette.buttonText
                        enabled: have.item !== null && want.item !== null
                        ToolTip.visible: hovered
                        ToolTip.text: win.pinned ? "Remove this trade from the sidebar" : "Keep this trade in the sidebar"
                        onClicked: Market.pin(have.item.id, want.item.id, !win.pinned)
                    }
                }

                // The better route, made to stand out.
                Item {
                    visible: win.better
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                    implicitHeight: betterContent.implicitHeight + 24
                    AccentTint { anchors.fill: parent; accent: theme.positive; bar: theme.positive; active: true }

                    ColumnLayout {
                        id: betterContent
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 12 }
                        spacing: 6
                        Label {
                            text: win.better ? win.conversion.better_title : ""
                            color: theme.positive
                            font.bold: true
                            font.pointSize: TextScale.points(13)
                        }
                        RouteLine {
                            points: win.better ? win.conversion.better : []
                            strong: true
                            arrowColor: theme.secondaryText
                            Layout.fillWidth: true
                        }
                    }
                }

                // The direct trade: the answer, or what the better route beats.
                ColumnLayout {
                    visible: win.conversion !== null && win.conversion.direct.length > 0
                    spacing: 4
                    Layout.fillWidth: true
                    Layout.topMargin: win.better ? 0 : 8
                    Label { text: win.better ? "Instead of straight across" : "Straight across"; color: theme.secondaryText }
                    RouteLine {
                        points: win.conversion ? win.conversion.direct : []
                        strong: !win.better
                        arrowColor: theme.secondaryText
                        Layout.fillWidth: true
                    }
                }

                Label {
                    visible: text !== ""
                    text: win.conversion ? win.conversion.note : ""
                    color: theme.secondaryText
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                }

                Button {
                    objectName: "checkRoute"
                    readonly property int steps: win.conversion ? win.conversion.steps_to_check : 0
                    visible: steps > 0
                    text: "Check on the exchange (" + steps + (steps === 1 ? " trade request)" : " trade requests)")
                    // Not while a changed field is about to replace the route.
                    enabled: !Market.busy && !convertTimer.running
                    Layout.fillWidth: true
                    onClicked: Market.check()
                }

                // The route at the cheapest offers right now.
                Repeater {
                    objectName: "checkedRoute"
                    model: CheckedRoute
                    delegate: RowLayout {
                        id: step
                        required property string text
                        required property string url
                        Layout.fillWidth: true
                        Label {
                            objectName: "stepText"
                            text: step.text
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                        ToolButton {
                            objectName: "openStep"
                            visible: step.url !== ""
                            icon.source: theme.iconSource("qml/icons/external-link.svg")
                            icon.color: win.palette.windowText
                            Accessible.name: "Open on the trade site"
                            ToolTip.visible: hovered
                            ToolTip.text: "Open on the trade site"
                            onClicked: Qt.openUrlExternally(step.url)
                        }
                    }
                }

                Label {
                    objectName: "marketError"
                    visible: Market.error !== ""
                    text: Market.error
                    color: theme.danger
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }

                Item { Layout.fillHeight: true }

                RowLayout {
                    Layout.fillWidth: true
                    BusyIndicator { running: Market.busy; visible: running; Layout.preferredHeight: 20; Layout.preferredWidth: 20 }
                    Label {
                        text: win.conversion ? win.conversion.rates : "Rates: trades on GGG's Currency Exchange in the last hour"
                        color: theme.faintText
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
            }
        }
    }
}

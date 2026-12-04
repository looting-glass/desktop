import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass

// The currency window: pick what you have (and what you want) to see its price and the best
// way to trade it, from GGG's Currency Exchange history; check a route on the bulk exchange.
// Pinned trades sit in a sidebar, one click from filling both fields.
ApplicationWindow {
    id: win
    title: "Looting Glass — Currency"
    width: 700
    height: 520
    minimumWidth: 600
    minimumHeight: 420
    visible: false
    AppTheme { id: theme; target: win.palette }

    readonly property var pins: Market.pins !== "" ? JSON.parse(Market.pins) : []
    readonly property var conversion: Market.conversion !== "" ? JSON.parse(Market.conversion) : null
    readonly property var checked: Market.checked !== "" ? JSON.parse(Market.checked) : []
    readonly property bool better: conversion !== null && conversion.better.length > 0
    // Whether `pin` is the trade in the fields.
    function inFields(pin) {
        return have.item !== null && want.item !== null && pin.have.id === have.item.id && pin.want.id === want.item.id
    }
    readonly property bool pinned: pins.some(inFields)

    onVisibleChanged: if (visible) Market.load()

    // LOOTINGGLASS_SNAPSHOT: save the window converting 300 exalted into divine as currency.png.
    function snapshot(dir) {
        show()
        snapTimer.dir = dir
        snapPick.start()
    }
    Timer {
        id: snapPick
        interval: 1500
        onTriggered: {
            const first = q => JSON.parse(Market.search(q))[0] || null
            amountField.text = "300"
            have.item = first("exalted orb")
            want.item = first("divine orb")
            snapTimer.start()
        }
    }
    Timer {
        id: snapTimer
        property string dir
        interval: 1500
        onTriggered: page.grabToImage(r => {
            r.saveToFile(dir + "/currency.png")
            console.warn("snapshot: currency saved")
        })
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

    // A route as icons and amounts: "[icon] 300 Exalted Orb → [icon] 16.7 Chaos Orb → …".
    component RouteLine: Flow {
        id: line
        property var steps: []
        property bool strong: false
        required property color arrowColor
        spacing: 6
        Repeater {
            model: line.steps.length > 0 ? [{ icon: line.steps[0].from_icon, amount: line.steps[0].amount, name: line.steps[0].from }]
                                           .concat(line.steps.map(s => ({ icon: s.to_icon, amount: s.got, name: s.to })))
                                         : []
            delegate: Row {
                required property var modelData
                required property int index
                spacing: 6
                Label { visible: index > 0; text: "→"; color: line.arrowColor; anchors.verticalCenter: parent.verticalCenter }
                ItemIcon { source: modelData.icon; visible: status === Image.Ready; anchors.verticalCenter: parent.verticalCenter }
                Label {
                    text: modelData.amount + " " + modelData.name
                    font.bold: line.strong
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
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
                Layout.preferredWidth: 210
                Layout.fillHeight: true

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 4

                    Label { text: "Pinned trades"; font.bold: true; Layout.margins: 4 }
                    Label {
                        visible: win.pins.length === 0
                        text: "Pick what you have and want, then pin the trade to keep it here."
                        color: theme.secondaryText
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                        Layout.margins: 4
                    }
                    ListView {
                        model: win.pins
                        clip: true
                        spacing: 2
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        ScrollBar.vertical: ScrollBar {}

                        delegate: ItemDelegate {
                            id: pinRow
                            required property var modelData
                            width: ListView.view.width
                            highlighted: win.inFields(modelData)
                            readonly property color textColor: highlighted ? win.palette.highlightedText : win.palette.windowText
                            Accessible.name: modelData.have.name + " into " + modelData.want.name
                            onClicked: {
                                have.item = modelData.have
                                want.item = modelData.want
                            }
                            contentItem: RowLayout {
                                spacing: 4
                                ColumnLayout {
                                    spacing: 0
                                    Layout.fillWidth: true
                                    RowLayout {
                                        spacing: 4
                                        ItemIcon { source: pinRow.modelData.have.icon }
                                        Label { text: pinRow.modelData.have.name; color: pinRow.textColor; elide: Text.ElideRight; Layout.fillWidth: true }
                                    }
                                    RowLayout {
                                        spacing: 4
                                        ItemIcon { source: pinRow.modelData.want.icon }
                                        Label { text: "→ " + pinRow.modelData.want.name; color: pinRow.textColor; elide: Text.ElideRight; Layout.fillWidth: true }
                                    }
                                }
                                ToolButton {
                                    icon.source: "qrc:/lootingglass/icons/close.svg"
                                    icon.color: pinRow.textColor
                                    focusPolicy: Qt.TabFocus
                                    Accessible.name: "Unpin " + pinRow.modelData.have.name + " into " + pinRow.modelData.want.name
                                    ToolTip.visible: hovered
                                    ToolTip.text: "Unpin"
                                    onClicked: Market.pin(pinRow.modelData.have.id, pinRow.modelData.want.id, false)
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
                    Label { text: "Currency"; font.pointSize: Qt.application.font.pointSize * 1.35 }
                    Item { Layout.fillWidth: true }
                    Label { text: Backend.gameLabel; color: theme.secondaryText }
                }

                Label { text: "You have"; color: theme.secondaryText }
                RowLayout {
                    spacing: 8
                    Layout.fillWidth: true
                    TextField {
                        id: amountField
                        text: "1"
                        // A point for decimals in every locale, as Number() reads it.
                        validator: DoubleValidator { bottom: 0; locale: "C" }
                        horizontalAlignment: Text.AlignRight
                        Layout.preferredWidth: 72
                        Accessible.name: "Amount"
                        onTextEdited: win.convertSoon()
                    }
                    ItemPicker {
                        id: have
                        placeholder: "Search what you have"
                        appTheme: theme
                        Layout.fillWidth: true
                        onItemChanged: win.convertSoon()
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
                        placeholder: "Search what you want"
                        appTheme: theme
                        Layout.fillWidth: true
                        onItemChanged: win.convertSoon()
                    }
                    Button {
                        text: win.pinned ? "Unpin" : "Pin trade"
                        icon.source: "qrc:/lootingglass/icons/pin.svg"
                        icon.color: win.pinned ? win.palette.highlight : win.palette.buttonText
                        enabled: have.item !== null && want.item !== null
                        ToolTip.visible: hovered
                        ToolTip.text: win.pinned ? "Remove this trade from the sidebar" : "Keep this trade in the sidebar"
                        onClicked: Market.pin(have.item.id, want.item.id, !win.pinned)
                    }
                }

                // The better route, made to stand out.
                Rectangle {
                    visible: win.better
                    radius: 6
                    color: Qt.rgba(theme.positive.r, theme.positive.g, theme.positive.b, 0.12)
                    border.color: theme.positive
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                    implicitHeight: betterContent.implicitHeight + 24

                    ColumnLayout {
                        id: betterContent
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 12 }
                        spacing: 6
                        Label {
                            text: win.conversion && win.conversion.gain !== ""
                                  ? win.conversion.gain + " more through " + win.conversion.better[0].to
                                  : "Through " + (win.better ? win.conversion.better[0].to : "")
                            color: theme.positive
                            font.bold: true
                            font.pointSize: Qt.application.font.pointSize * 1.3
                        }
                        RouteLine {
                            steps: win.better ? win.conversion.better : []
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
                        steps: win.conversion ? win.conversion.direct : []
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
                    model: win.checked
                    delegate: RowLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        Label {
                            text: modelData.got !== ""
                                  ? modelData.amount + " " + modelData.from + " → " + modelData.got + " " + modelData.to
                                    + "  (" + modelData.offer + ", stock " + modelData.stock + ")"
                                  : modelData.from + " → " + modelData.to + ": " + modelData.offer
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                        ToolButton {
                            visible: modelData.url !== ""
                            icon.source: "qrc:/lootingglass/icons/external-link.svg"
                            icon.color: win.palette.windowText
                            Accessible.name: "Open on the trade site"
                            ToolTip.visible: hovered
                            ToolTip.text: "Open on the trade site"
                            onClicked: Qt.openUrlExternally(modelData.url)
                        }
                    }
                }

                Label {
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
                        text: win.conversion && win.conversion.hour > 0
                              ? "Rates: trades on GGG's Currency Exchange, " + Qt.formatTime(new Date(win.conversion.hour * 1000), "HH:mm")
                                + "–" + Qt.formatTime(new Date((win.conversion.hour + 3600) * 1000), "HH:mm")
                              : "Rates: trades on GGG's Currency Exchange in the last hour"
                        color: theme.faintText
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
            }
        }
    }
}

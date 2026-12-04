import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass

// The currency window: pick what you have (and what you want) to see its price and the best
// way to trade it, from GGG's Currency Exchange history; check a route on the bulk exchange.
ApplicationWindow {
    id: win
    title: "Looting Glass — Currency"
    width: 440
    height: 560
    minimumWidth: 380
    minimumHeight: 420
    visible: false
    AppTheme { id: theme; target: win.palette }

    readonly property var pins: Market.pins !== "" ? JSON.parse(Market.pins) : []
    readonly property var pinnedIds: pins.map(p => p.id)
    readonly property var conversion: Market.conversion !== "" ? JSON.parse(Market.conversion) : null
    readonly property var checked: Market.checked !== "" ? JSON.parse(Market.checked) : []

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

    // "300 Exalted Orb → 16.7 Chaos Orb → 0.83 Divine Orb"
    function routeText(steps) {
        if (steps.length === 0) return ""
        return steps[0].amount + " " + steps[0].from + steps.map(s => " → " + s.got + " " + s.to).join("")
    }

    Rectangle {
        id: page
        anchors.fill: parent
        color: win.palette.window

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 16
            spacing: 8

            RowLayout {
                Label { text: "Currency"; font.pointSize: Qt.application.font.pointSize * 1.35 }
                Item { Layout.fillWidth: true }
                Label { text: Backend.gameLabel; color: theme.secondaryText }
            }

            // Pinned items: click for what you have, Shift+click for what you want.
            Flow {
                visible: win.pins.length > 0
                spacing: 6
                Layout.fillWidth: true
                Repeater {
                    model: win.pins
                    delegate: Button {
                        required property var modelData
                        flat: true
                        icon.source: modelData.icon
                        icon.color: "transparent"
                        text: modelData.name
                        ToolTip.visible: hovered
                        ToolTip.text: "Click: you have · Shift+click: you want"
                        onClicked: {
                            if (Qt.application.keyboardModifiers & Qt.ShiftModifier) want.item = modelData
                            else have.item = modelData
                        }
                    }
                }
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
                    pinnedIds: win.pinnedIds
                    theme: theme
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
            ItemPicker {
                id: want
                placeholder: "Search what you want"
                pinnedIds: win.pinnedIds
                theme: theme
                Layout.fillWidth: true
                onItemChanged: win.convertSoon()
            }

            // The trades: direct, and better through one item in between.
            ColumnLayout {
                visible: win.conversion !== null
                spacing: 6
                Layout.fillWidth: true
                Layout.topMargin: 8

                Label {
                    visible: text !== ""
                    text: win.conversion ? win.conversion.note : ""
                    color: theme.secondaryText
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Label { text: "Direct"; color: theme.secondaryText; visible: direct.text !== "" }
                Label {
                    id: direct
                    text: win.conversion ? win.routeText(win.conversion.direct) : ""
                    visible: text !== ""
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Label {
                    visible: better.text !== ""
                    text: win.conversion && win.conversion.gain !== ""
                          ? "Better through " + win.conversion.better[0].to + ": " + win.conversion.gain + " more"
                          : "Through one item in between"
                    color: theme.positive
                }
                Label {
                    id: better
                    text: win.conversion ? win.routeText(win.conversion.better) : ""
                    visible: text !== ""
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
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

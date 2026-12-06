import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass

// Manual price check: paste item text copied from the game; results open in the overlay.
ApplicationWindow {
    id: win
    title: "Looting Glass"
    width: 560
    height: 460
    minimumWidth: 420
    minimumHeight: 340
    visible: false
    AppTheme { id: theme; target: win.palette }
    FirstFrameMark { window: win; mark: "manual" }

    function check() {
        const err = Backend.checkText(input.text)
        error.text = err
    }

    onVisibleChanged: if (visible) { error.text = ""; input.forceActiveFocus() }

    // LOOTINGGLASS_SNAPSHOT: save the window with sample item text as manual-check.png.
    function snapshot(dir) {
        show()
        input.text = Backend.demoText
        snapTimer.dir = dir
        snapTimer.start()
    }
    Timer {
        id: snapTimer
        property string dir
        interval: 800
        onTriggered: page.grabToImage(r => {
            r.saveToFile(dir + "/manual-check.png")
            console.warn("snapshot: manual saved")
        })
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
                spacing: 8
                Image {
                    source: "qrc:/lootingglass/icons/lootingglass.svg"
                    sourceSize: Qt.size(40, 40)
                    Layout.preferredWidth: 40
                    Layout.preferredHeight: 40
                }
                ColumnLayout {
                    spacing: 0
                    Label { text: "Manual price check"; font.pointSize: Qt.application.font.pointSize * 1.35 }
                    Label {
                        text: "Checking against " + Backend.gameLabel
                        color: theme.secondaryText
                    }
                }
                Item { Layout.fillWidth: true }
                ToolButton {
                    objectName: "settings"
                    icon.name: theme.desktopIcons ? "configure" : ""
                    icon.color: theme.desktopIcons ? undefined : win.palette.windowText
                    icon.source: "qrc:/lootingglass/icons/settings.svg"
                    text: "Settings"
                    display: AbstractButton.IconOnly
                    ToolTip.visible: hovered
                    ToolTip.text: "Settings"
                    onClicked: Backend.openSettingsWindow()
                }
            }

            Label {
                text: "Hover an item in game, press Ctrl+C (or Ctrl+Alt+C for full mod details), then paste it below."
                wrapMode: Text.Wrap
                color: theme.secondaryText
                Layout.fillWidth: true
            }

            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                TextArea {
                    id: input
                    objectName: "itemText"
                    placeholderText: "Item Class: Boots\nRarity: Rare\n…"
                    font.family: "monospace"
                    wrapMode: TextEdit.NoWrap
                    selectByMouse: true
                    onTextChanged: error.text = ""
                    Keys.onPressed: (e) => {
                        if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && (e.modifiers & Qt.ControlModifier)) {
                            win.check()
                            e.accepted = true
                        }
                    }
                }
            }

            Label {
                id: error
                objectName: "checkError"
                visible: text !== ""
                color: theme.danger
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }

            RowLayout {
                Layout.fillWidth: true
                Button {
                    objectName: "paste"
                    text: "Paste"
                    icon.name: theme.desktopIcons ? "edit-paste" : ""
                    icon.source: "qrc:/lootingglass/icons/paste.svg"
                    onClicked: { input.selectAll(); input.paste() }
                }
                Button {
                    objectName: "clear"
                    text: "Clear"
                    icon.name: theme.desktopIcons ? "edit-clear" : ""
                    icon.source: "qrc:/lootingglass/icons/clear.svg"
                    enabled: input.text !== ""
                    onClicked: input.clear()
                }
                Item { Layout.fillWidth: true }
                Label { text: "Ctrl+Enter"; color: theme.faintText }
                Button {
                    objectName: "checkPrice"
                    text: "Check price"
                    icon.source: "qrc:/lootingglass/icons/lootingglass.svg"
                    icon.color: "transparent"
                    highlighted: true
                    enabled: input.text.trim() !== ""
                    onClicked: win.check()
                }
            }
        }
    }
}

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// The map check (PoE 1 maps, PoE 2 waystones), shown above the price check: the map's mods
// coloured by the player's marks, and a stash search that leaves out the deadly ones. Clicking a
// mod asks for its next mark with `marked`: neutral → annoying → deadly → neutral.
ColumnLayout {
    id: view
    // The window's AppTheme, for the signal and faded colours.
    required property var appTheme
    // The map check as JSON gives it (`map_check_ui::MapCheck`: `mapcheck::MapView` and its stash
    // search), or null.
    property var map: null
    // The stash search from the deadly marks; null while it's being built.
    readonly property var search: map && map.search ? map.search : null
    // The mod with this template should get the mark `level` ("" for none).
    signal marked(string template, string level)
    spacing: 6

    // The mark a click moves a mod on to.
    function nextLevel(level) {
        return level === "" ? "annoying" : level === "annoying" ? "deadly" : ""
    }
    function levelColor(level) {
        return level === "deadly" ? appTheme.danger : level === "annoying" ? appTheme.caution : palette.windowText
    }

    Flow {
        Layout.fillWidth: true
        spacing: 6
        Chip { appTheme: view.appTheme; visible: view.map && view.map.tier != null; text: "Tier " + (view.map ? view.map.tier : "") }
        Repeater {
            model: view.map ? view.map.bonuses : []
            Chip { required property var modelData; appTheme: view.appTheme; text: modelData[0] + " +" + modelData[1] + "%" }
        }
        Chip { appTheme: view.appTheme; visible: view.map && view.map.corrupted; text: "Corrupted"; warn: true }
    }
    RowLayout {
        Layout.fillWidth: true
        Label {
            objectName: "markCount"
            readonly property int deadly: view.map ? view.map.deadly : 0
            readonly property int annoying: view.map ? view.map.annoying : 0
            text: deadly > 0 ? deadly + (deadly === 1 ? " deadly mod" : " deadly mods") + (annoying > 0 ? " · " + annoying + " annoying" : "")
                : annoying > 0 ? annoying + (annoying === 1 ? " annoying mod" : " annoying mods")
                : "No marked mods"
            font.bold: deadly + annoying > 0
            color: deadly > 0 ? view.appTheme.danger : annoying > 0 ? view.appTheme.caution : view.appTheme.faintText
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        // A stash search for everything without your deadly mods (`stash_search.rs`).
        CopyButton {
            id: stashSearchCopy
            objectName: "stashSearchCopy"
            appTheme: view.appTheme
            label: "Copy stash search"
            copied: view.search ? view.search.text : ""
        }
    }
    // Once it's copied, where it goes (the game's own search box); before that, what the search
    // leaves out, or why there's none yet (no deadly marks), which the dimmed button can't say.
    Label {
        id: searchNotice
        objectName: "searchNotice"
        property bool copied: false
        Connections {
            target: stashSearchCopy
            function onTriggered() { searchNotice.copied = true }
        }
        Connections {
            target: view
            function onMapChanged() { searchNotice.copied = false }
        }
        visible: text !== ""
        text: !view.search ? ""
              : copied ? (view.search.how_to + " " + view.search.notice).trim()
              : view.search.notice
        font.pointSize: TextScale.points(8)
        color: view.search && view.search.warn ? view.appTheme.caution : view.appTheme.secondaryText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    Repeater {
        model: view.map ? view.map.mods : []
        Rectangle {
            id: modRow
            required property var modelData
            readonly property string level: modelData.level
            readonly property color tint: view.levelColor(level)
            Layout.fillWidth: true
            implicitHeight: modLine.implicitHeight + 12
            radius: 4
            color: level === "" ? (modMouse.containsMouse ? Colors.fade(tint, 0.06) : "transparent")
                                : Colors.fade(tint, modMouse.containsMouse ? 0.24 : 0.16)
            border.color: level === "" ? "transparent" : tint
            RowLayout {
                id: modLine
                anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; leftMargin: 8; rightMargin: 8 }
                Label {
                    text: modRow.modelData.text
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Label {
                    visible: modRow.level !== ""
                    text: modRow.level === "deadly" ? "Deadly" : "Annoying"
                    font.pointSize: TextScale.points(8)
                    font.bold: true
                    font.capitalization: Font.AllUppercase
                    color: modRow.tint
                }
            }
            MouseArea {
                id: modMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: view.marked(modRow.modelData.template, view.nextLevel(modRow.level))
            }
            ToolTip.visible: modMouse.containsMouse
            ToolTip.delay: 800
            ToolTip.text: "Click to mark: annoying → deadly → clear"
        }
    }
    Label {
        text: "Click a mod to mark it. Marks are kept for your next maps."
        font.pointSize: TextScale.points(8)
        color: view.appTheme.faintText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
}

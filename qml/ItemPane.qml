// Bound: the delegates read the pane's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// The item pane: one listing's item beside the overlay's listings. Which listing it is, then the
// item's art beside its name, base, rarity, requirements and marks on a band in its rarity's
// colour, then its properties as tiles, its sockets, then its mods under a heading per kind
// (implicit, rune, explicit, crafted, …), each affix with its rank ("P6": a prefix of rank 6) and
// what that rank rolls; a mod that one of your enabled filters searches for has the filter rows'
// accent bar, with your roll beside it. Hide asks to close it with hideClicked; the overlay
// decides what that does, and closes it on Esc too.
ScrollView {
    id: pane
    // The window's AppTheme, for the faded, signal and selection colours.
    required property var appTheme
    // The open listing's item above its mods, as JSON parsed (`ItemPane` in src/item_pane.rs),
    // or null with none open.
    required property var item
    // The item's mod lines, each with the roles text, kind, firstOfKind, rank, topRank, range,
    // matched and yourRoll: `PaneMods` (src/pane_mods_model.rs) in the overlay.
    required property var mods
    signal hideClicked()

    // The theme colour the item's name takes for its rarity (`NameColour` in src/item_pane.rs).
    readonly property color nameColor: ({ caution: appTheme.caution, accent: palette.highlight, text: palette.windowText })[item?.name_colour]
                                       ?? palette.windowText
    readonly property var tiles: item?.tiles ?? []
    readonly property var lines: item?.lines ?? []
    // The sockets, as `Sockets` (src/trade/listed_item/sockets.rs) writes them: their kind,
    // "linked" (PoE 1), "augment" (PoE 2) or "none", and what that kind has.
    readonly property var sockets: item?.sockets ?? ({ kind: "none" })

    visible: item !== null
    contentWidth: availableWidth
    clip: true

    // A line that wraps rather than widening the pane.
    component Line: Label {
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    // A section's heading with a rule, as the overlay's filter groups have, and what the section
    // comes to at the rule's end.
    component Heading: RowLayout {
        id: heading
        property string title
        property string detail
        spacing: 8
        Layout.fillWidth: true
        Layout.topMargin: 14
        Layout.bottomMargin: 2
        Label {
            text: heading.title
            font.pointSize: TextScale.points(8)
            font.bold: true
            font.capitalization: Font.AllUppercase
            color: pane.appTheme.secondaryText
        }
        Rectangle {
            implicitHeight: 1
            Layout.fillWidth: true
            color: Colors.fade(pane.palette.windowText, 0.2)
        }
        Label {
            visible: text !== ""
            text: heading.detail
            font.pointSize: TextScale.points(8)
            color: pane.appTheme.secondaryText
        }
    }

    // A property's value, big, over its name.
    component Tile: Rectangle {
        id: tile
        required property string name
        required property string value
        // Raised by the item's own mods or quality: the game shows these in blue.
        property bool augmented: false
        Layout.fillWidth: true
        // Shares a row's width evenly with the other tiles.
        Layout.preferredWidth: 1
        implicitHeight: tileText.implicitHeight + 16
        radius: 6
        color: Colors.fade(pane.palette.windowText, 0.06)
        ColumnLayout {
            id: tileText
            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 10 }
            spacing: 1
            Label {
                text: tile.value
                font.pointSize: TextScale.points(14)
                font.bold: true
                elide: Text.ElideRight
                Layout.fillWidth: true
                color: tile.augmented ? pane.palette.highlight : pane.palette.windowText
            }
            Label {
                text: tile.name
                font.pointSize: TextScale.points(8)
                font.capitalization: Font.AllUppercase
                elide: Text.ElideRight
                Layout.fillWidth: true
                color: pane.appTheme.secondaryText
            }
        }
    }

    ColumnLayout {
        width: pane.availableWidth
        spacing: 6

        // Hide first, at the pane's edge beside the listings, then which listing it is.
        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Button {
                objectName: "hideButton"
                text: "Hide"
                // Back toward the listings beside it, as a back button points; the rows' chevrons
                // point the other way, to open.
                icon.name: pane.appTheme.desktopIcons ? "go-previous" : ""
                icon.source: pane.appTheme.iconSource("qml/icons/chevron-left.svg")
                icon.color: pane.appTheme.iconTint
                onClicked: pane.hideClicked()
            }
            Line {
                text: pane.item?.listing ?? ""
                color: pane.appTheme.secondaryText
            }
        }
        Line {
            objectName: "filterMatches"
            visible: text !== ""
            text: pane.item?.filter_matches ?? ""
            color: pane.appTheme.secondaryText
        }

        // The item's art and what it is, on a band fading from its rarity's colour.
        Rectangle {
            Layout.fillWidth: true
            Layout.topMargin: 4
            implicitHeight: hero.implicitHeight + 20
            radius: 8
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Colors.fade(pane.nameColor, 0.16) }
                GradientStop { position: 1; color: Colors.fade(pane.nameColor, 0.02) }
            }
            border.color: Colors.fade(pane.nameColor, 0.3)

            RowLayout {
                id: hero
                anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 10 }
                spacing: 12
                ItemIcon {
                    id: art
                    objectName: "itemArt"
                    // Art that doesn't load leaves the name the band's room rather than a gap.
                    visible: art.url !== "" && art.status !== Image.Error
                    url: pane.item?.icon ?? ""
                    size: TextScale.pixels(84)
                    Layout.alignment: Qt.AlignVCenter
                }
                ColumnLayout {
                    spacing: 3
                    Layout.fillWidth: true
                    Line {
                        text: pane.item?.name ?? ""
                        font.pointSize: TextScale.points(14)
                        font.bold: true
                        color: pane.nameColor
                    }
                    Line {
                        objectName: "baseLine"
                        visible: text !== ""
                        text: pane.item?.base ?? ""
                        font.bold: true
                    }
                    Line {
                        text: pane.item?.rarity_line ?? ""
                        color: pane.appTheme.secondaryText
                    }
                    Line {
                        visible: (pane.item?.requirements ?? "") !== ""
                        text: "Requires " + (pane.item?.requirements ?? "")
                        color: pane.appTheme.secondaryText
                    }
                    // What sets the item apart: its states, then its influences.
                    Flow {
                        readonly property var marks: pane.item?.marks ?? []
                        visible: marks.length > 0
                        spacing: 6
                        Layout.fillWidth: true
                        Layout.topMargin: 3
                        Repeater {
                            model: parent.marks
                            delegate: Chip {
                                required property var modelData
                                appTheme: pane.appTheme
                                warn: modelData.warn
                                text: modelData.text
                            }
                        }
                    }
                }
            }
        }

        Heading {
            visible: pane.tiles.length + pane.lines.length > 0
            title: "Properties"
        }
        Repeater {
            model: pane.lines
            delegate: Line {
                required property string modelData
                text: modelData
            }
        }
        GridLayout {
            visible: pane.tiles.length > 0
            columns: 3
            columnSpacing: 6
            rowSpacing: 6
            Layout.fillWidth: true
            Repeater {
                model: pane.tiles
                delegate: Tile {
                    required property var modelData
                    name: modelData.name
                    value: modelData.value
                    augmented: modelData.augmented
                }
            }
        }

        // The sockets as the item's game has them.
        Heading {
            visible: pane.sockets.kind !== "none"
            title: "Sockets"
            detail: pane.item?.sockets_summary ?? ""
        }
        LinkedSockets {
            visible: pane.sockets.kind === "linked"
            columns: pane.sockets.columns ?? 0
            sockets: pane.sockets.sockets ?? []
            linkFill: pane.sockets.link_fill ?? "transparent"
        }
        AugmentSockets {
            visible: pane.sockets.kind === "augment"
            appTheme: pane.appTheme
            slots: pane.sockets.slots ?? []
            Layout.fillWidth: true
        }

        Repeater {
            model: pane.mods
            delegate: ColumnLayout {
                id: modLine
                objectName: "modLine"
                required property string text
                required property string kind
                required property bool firstOfKind
                required property string rank
                required property bool topRank
                required property string range
                required property bool matched
                required property string yourRoll
                spacing: 6
                Layout.fillWidth: true
                Heading {
                    visible: modLine.firstOfKind
                    title: modLine.kind
                }
                // The line, on the filter rows' accent bar where one of your filters searches for it.
                Item {
                    implicitHeight: modRow.implicitHeight + 4
                    Layout.fillWidth: true
                    AccentTint {
                        anchors.fill: parent
                        accent: pane.palette.highlight
                        bar: pane.appTheme.selectionBar
                        active: modLine.matched
                    }
                    RowLayout {
                        id: modRow
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.leftMargin: 10
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 10
                        // The affix's rank, in a column of its own so the mods line up, empty for a
                        // mod without one; rank 1, the best, in the accent.
                        Label {
                            objectName: "rankTag"
                            text: modLine.rank
                            horizontalAlignment: Text.AlignHCenter
                            font.pointSize: TextScale.points(8)
                            font.bold: true
                            color: modLine.topRank ? pane.palette.highlight : pane.appTheme.secondaryText
                            Layout.preferredWidth: TextScale.pixels(30)
                            Layout.alignment: Qt.AlignTop
                            topPadding: 2
                            bottomPadding: 2
                            background: Rectangle {
                                visible: modLine.rank !== ""
                                radius: 4
                                color: modLine.topRank ? Colors.fade(pane.palette.highlight, 0.18)
                                                       : Colors.fade(pane.palette.windowText, 0.08)
                            }
                        }
                        Line { text: modLine.text }
                        Label {
                            visible: modLine.range !== ""
                            text: modLine.range
                            font.pointSize: TextScale.points(8)
                            color: pane.appTheme.faintText
                            Layout.alignment: Qt.AlignTop
                            topPadding: 2
                        }
                        // Your own roll on the filter it matches.
                        Label {
                            objectName: "yourRoll"
                            visible: modLine.yourRoll !== ""
                            text: "yours " + modLine.yourRoll
                            font.pointSize: TextScale.points(8)
                            font.bold: true
                            color: pane.palette.highlight
                            Layout.alignment: Qt.AlignTop
                            topPadding: 2
                            rightPadding: 4
                        }
                    }
                }
            }
        }

        Line {
            text: "Esc hides"
            font.pointSize: TextScale.points(8)
            color: pane.appTheme.faintText
            Layout.topMargin: 14
        }
    }
}

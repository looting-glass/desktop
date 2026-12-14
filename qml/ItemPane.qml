// Bound: the delegates read the pane's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "colors.js" as Colors
import "textScale.js" as TextScale

// The item pane: one listing's item beside the overlay's listings. Which listing it is, then the
// item's art beside its name, base, rarity, requirements and states on a band in its rarity's
// colour, then its properties as tiles, its sockets, then its mods under a heading per kind
// (rune, implicit, explicit, crafted, …), each affix with its tier ("P6": a tier 6 prefix) and
// what that tier rolls. Hide and Esc close it with hideClicked; the overlay decides what that does.
ScrollView {
    id: pane
    // The window's AppTheme, for the faded, signal and selection colours.
    required property var appTheme
    // The open listing's item above its mods, as JSON parsed (`ItemPane` in src/item_pane.rs),
    // or null with none open.
    required property var item
    // The item's mod lines, each with the roles text, kind, firstOfKind, tier, topTier and range:
    // `PaneMods` (src/pane_mods_model.rs) in the overlay.
    required property var mods
    signal hideClicked()

    // The name's colour, as near the game's rarity colour as the theme has one: rare and unique
    // items in the caution colour (the game's yellow and orange), magic ones in the accent.
    readonly property color rarityColor: {
        switch (item?.rarity) {
        case "Rare":
        case "Unique": return appTheme.caution
        case "Magic": return palette.highlight
        default: return palette.windowText
        }
    }
    // Properties with a value get a tile; the rest ("Grants Herald of Ice skill") read as lines.
    readonly property var properties: item?.properties ?? []
    readonly property var tiles: properties.filter(p => p.value !== "")
    // The sockets, as `Sockets` (src/trade/listed_item/sockets.rs) writes them: their kind,
    // "linked" (PoE 1), "augment" (PoE 2) or "none", and what that kind has.
    readonly property var sockets: item?.sockets ?? ({ kind: "none" })

    visible: item !== null
    contentWidth: availableWidth
    clip: true

    // Esc closes the pane before the overlay: the overlay's own Esc is off while the pane shows.
    Shortcut { enabled: pane.visible; sequence: "Escape"; onActivated: pane.hideClicked() }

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

        // The item's art and what it is, on a band fading from its rarity's colour.
        Rectangle {
            Layout.fillWidth: true
            Layout.topMargin: 4
            implicitHeight: hero.implicitHeight + 20
            radius: 8
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Colors.fade(pane.rarityColor, 0.16) }
                GradientStop { position: 1; color: Colors.fade(pane.rarityColor, 0.02) }
            }
            border.color: Colors.fade(pane.rarityColor, 0.3)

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
                        visible: text !== ""
                        text: pane.item?.name ?? ""
                        font.pointSize: TextScale.points(14)
                        font.bold: true
                        color: pane.rarityColor
                    }
                    Line {
                        text: pane.item?.type_line ?? ""
                        font.bold: true
                        color: pane.item?.name === "" ? pane.rarityColor : pane.palette.windowText
                    }
                    Line {
                        text: [pane.item?.rarity, pane.item?.item_level != null ? "Item level " + pane.item.item_level : ""]
                              .filter(part => part).join(" · ")
                        color: pane.appTheme.secondaryText
                    }
                    Line {
                        visible: (pane.item?.requirements ?? "") !== ""
                        text: "Requires " + (pane.item?.requirements ?? "")
                        color: pane.appTheme.secondaryText
                    }
                    // What sets the item apart: its states, then its influences.
                    Flow {
                        readonly property var marks: [
                            pane.item?.corrupted ? "Corrupted" : "",
                            pane.item?.mirrored ? "Mirrored" : "",
                            pane.item?.unidentified ? "Unidentified" : "",
                        ].filter(mark => mark).concat(pane.item?.influences ?? [])
                        visible: marks.length > 0
                        spacing: 6
                        Layout.fillWidth: true
                        Layout.topMargin: 3
                        Repeater {
                            model: parent.marks
                            delegate: Chip {
                                required property string modelData
                                appTheme: pane.appTheme
                                warn: modelData === "Corrupted"
                                text: modelData
                            }
                        }
                    }
                }
            }
        }

        Heading {
            visible: pane.properties.length > 0
            title: "Properties"
        }
        Repeater {
            model: pane.properties.filter(p => p.value === "")
            delegate: Line {
                required property var modelData
                text: modelData.name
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
            appTheme: pane.appTheme
            columns: pane.sockets.columns ?? 0
            sockets: pane.sockets.sockets ?? []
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
                required property string text
                required property string kind
                required property bool firstOfKind
                required property string tier
                required property bool topTier
                required property string range
                spacing: 6
                Layout.fillWidth: true
                Heading {
                    visible: modLine.firstOfKind
                    title: modLine.kind
                }
                RowLayout {
                    spacing: 10
                    Layout.fillWidth: true
                    // The affix's tier, in a column of its own so the mods line up, empty for a
                    // mod without one; the best tier in the accent, as the filter rows show it.
                    Label {
                        objectName: "tierTag"
                        text: modLine.tier
                        horizontalAlignment: Text.AlignHCenter
                        font.pointSize: TextScale.points(8)
                        font.bold: true
                        color: modLine.topTier ? pane.palette.highlight : pane.appTheme.secondaryText
                        Layout.preferredWidth: TextScale.pixels(30)
                        Layout.alignment: Qt.AlignTop
                        topPadding: 2
                        bottomPadding: 2
                        background: Rectangle {
                            visible: modLine.tier !== ""
                            radius: 4
                            color: modLine.topTier ? Colors.fade(pane.palette.highlight, 0.18)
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

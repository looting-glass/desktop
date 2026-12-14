// Bound: the mod delegate reads the pane's id.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// The item pane: one listing's item beside the overlay's listings, laid out roughly as the game's
// tooltip has it. Which listing it is, the name, the properties and requirements, the sockets,
// then the mods under a heading per kind (implicit, explicit, crafted, …) and the item's states.
// Hide and Esc close it with hideClicked; the overlay decides what that does.
ScrollView {
    id: pane
    // The window's AppTheme, for the faded and warning colours.
    required property var appTheme
    // The open listing's item above its mods, as JSON parsed (`ItemPane` in src/item_pane.rs),
    // or null with none open.
    required property var item
    // The item's mod lines, each with the roles text, kind and firstOfKind: `PaneMods`
    // (src/pane_mods_model.rs) in the overlay.
    required property var mods
    signal hideClicked()

    visible: item !== null
    contentWidth: availableWidth
    clip: true

    // Esc closes the pane before the overlay: the overlay's own Esc is off while the pane shows.
    Shortcut { enabled: pane.visible; sequence: "Escape"; onActivated: pane.hideClicked() }

    // One line of the tooltip, which wraps rather than widening the pane.
    component Line: Label {
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }

    ColumnLayout {
        width: pane.availableWidth
        spacing: 4

        RowLayout {
            Layout.fillWidth: true
            Line {
                text: pane.item?.listing ?? ""
                font.pointSize: TextScale.points(8)
                color: pane.appTheme.secondaryText
            }
            Button {
                objectName: "hideButton"
                text: "Hide"
                flat: true
                onClicked: pane.hideClicked()
            }
        }
        Line {
            visible: text !== ""
            text: pane.item?.name ?? ""
            font.pointSize: TextScale.points(11)
            font.bold: true
            color: pane.palette.highlight
        }
        Line {
            text: pane.item?.type_line ?? ""
            font.bold: pane.item?.name === ""
        }
        Line {
            text: [pane.item?.rarity, pane.item?.item_level != null ? "Item Level " + pane.item.item_level : ""]
                  .filter(part => part).join(" · ")
            color: pane.appTheme.secondaryText
        }
        Line {
            visible: text !== ""
            text: (pane.item?.influences ?? []).join(", ")
            color: pane.appTheme.secondaryText
        }

        Rule {}
        Repeater {
            model: pane.item?.properties ?? []
            // Raised by the item's own mods or quality: the game shows these in blue.
            delegate: Line {
                required property var modelData
                text: modelData.text
                color: modelData.augmented ? pane.palette.highlight : pane.palette.windowText
            }
        }
        Line {
            visible: (pane.item?.requirements ?? "") !== ""
            text: "Requires " + (pane.item?.requirements ?? "")
            color: pane.appTheme.secondaryText
        }
        Line {
            visible: (pane.item?.sockets ?? "") !== ""
            text: "Sockets: " + (pane.item?.sockets ?? "")
        }

        Repeater {
            model: pane.mods
            delegate: ColumnLayout {
                id: modLine
                required property string text
                required property string kind
                required property bool firstOfKind
                spacing: 2
                Layout.fillWidth: true
                // Each kind's group under its heading, worded as the filter rows' tags.
                Label {
                    visible: modLine.firstOfKind
                    text: modLine.kind
                    font.pointSize: TextScale.points(7)
                    font.capitalization: Font.AllUppercase
                    color: pane.appTheme.faintText
                    Layout.topMargin: 6
                }
                Line { text: modLine.text }
            }
        }

        Flow {
            readonly property var marks: [
                pane.item?.corrupted ? "Corrupted" : "",
                pane.item?.mirrored ? "Mirrored" : "",
                pane.item?.unidentified ? "Unidentified" : "",
            ].filter(mark => mark)
            visible: marks.length > 0
            spacing: 6
            Layout.fillWidth: true
            Layout.topMargin: 6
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

    // A thin line between the item's header and its properties.
    component Rule: Rectangle {
        implicitHeight: 1
        Layout.fillWidth: true
        Layout.topMargin: 2
        Layout.bottomMargin: 2
        // As the line between the pane and the overlay.
        color: pane.palette.mid
    }
}

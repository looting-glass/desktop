import QtQuick
import QtTest
import "../../qml"

// The item pane on its own, on a model with the Rust PaneMods model's roles: it shows the listed
// item as the tooltip lays it out, and Hide and Esc ask to close it.
Item {
    width: 380
    height: 600

    TestTheme { id: theme }

    ListModel { id: mods }

    ListingDetails {
        id: pane
        width: parent.width
        height: parent.height
        appTheme: theme
        item: null
        mods: mods
    }

    SignalSpy { id: hidden; target: pane; signalName: "hideClicked" }

    TestCase {
        name: "ListingDetails"
        when: windowShown

        // An `ItemPane` (src/item_pane.rs) as the overlay parses it.
        readonly property var boots: ({
            listing: "Listing 3 of 10 · 1 exalted · 9h ago", name: "Foe Trail", type_line: "Hunting Shoes",
            rarity: "Rare", item_level: 79, influences: [], icon: "",
            properties: [{ name: "Evasion Rating", value: "119", augmented: true }, { name: "Energy Shield", value: "38", augmented: false }],
            requirements: "Level 33, 26 Dex, 26 Int",
            sockets: { kind: "augment", slots: [{ name: "Lesser Desert Rune", icon: "" }, { name: "", icon: "" }] },
            sockets_summary: "1 of 2 filled",
            corrupted: true, mirrored: false, unidentified: false,
        })

        function init() {
            hidden.clear()
            mods.clear()
            pane.item = null
        }

        function open() {
            for (const line of [{ text: "+10% to Fire Resistance", kind: "rune", firstOfKind: true, tier: "", topTier: false, range: "" },
                                { text: "+35 to maximum Life", kind: "explicit", firstOfKind: true, tier: "P7", topTier: false, range: "30–39" },
                                { text: "+13% to Fire Resistance", kind: "explicit", firstOfKind: false, tier: "S1", topTier: true, range: "11–15" }])
                mods.append(line)
            pane.item = boots
            pane.forceActiveFocus()
        }

        function labelTexts(item) {
            let texts = item.text !== undefined && item.visible ? [item.text] : []
            for (const child of item.children)
                if (child.visible) texts = texts.concat(labelTexts(child))
            return texts
        }

        function findText(item, text) {
            if (item.text === text)
                return item
            for (const child of item.children) {
                const found = findText(child, text)
                if (found)
                    return found
            }
            return null
        }

        function test_hidden_with_no_listing_open() {
            verify(!pane.visible)
        }

        function test_the_item_reads_as_its_tooltip() {
            open()
            const texts = labelTexts(pane.contentItem)
            for (const text of ["Listing 3 of 10 · 1 exalted · 9h ago", "Foe Trail", "Hunting Shoes", "Rare · Item level 79", "Requires Level 33, 26 Dex, 26 Int",
                                "Properties", "Evasion Rating", "119", "Energy Shield", "38",
                                "Sockets", "1 of 2 filled", "Lesser Desert Rune", "Empty", "rune", "explicit", "P7", "30–39", "S1", "11–15", "+10% to Fire Resistance", "+35 to maximum Life",
                                "+13% to Fire Resistance", "Corrupted", "Esc hides"])
                verify(texts.includes(text), text)
            compare(texts.filter(text => text === "explicit").length, 1, "one heading per kind")
            compare(findText(pane.contentItem, "119").color, pane.palette.highlight, "raised by the item's mods")
            compare(findText(pane.contentItem, "38").color, pane.palette.windowText)
            verify(!texts.includes("Mirrored") && !texts.includes("Unidentified"))
        }

        function test_the_top_tier_stands_out() {
            open()
            const tags = findAllNamed(pane.contentItem, "tierTag")
            compare(tags.map(tag => tag.text), ["", "P7", "S1"])
            verify(!tags[0].background.visible, "no tag without a tier")
            compare(tags[1].color, theme.secondaryText)
            compare(tags[2].color, pane.palette.highlight)
        }

        function findAllNamed(item, name) {
            let found = item.objectName === name ? [item] : []
            for (const child of item.children)
                found = found.concat(findAllNamed(child, name))
            return found
        }

        function test_hide_asks_to_close_the_pane() {
            open()
            mouseClick(findAllNamed(pane.contentItem, "hideButton")[0])
            compare(hidden.count, 1)
        }

        function test_esc_asks_to_close_the_pane() {
            open()
            keyClick(Qt.Key_Escape)
            compare(hidden.count, 1)
        }
    }
}

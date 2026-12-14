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
            rarity: "Rare", item_level: 79, influences: [],
            properties: [{ text: "Evasion Rating: 119", augmented: true }, { text: "Energy Shield: 38", augmented: false }],
            requirements: "Level 33, 26 Dex, 26 Int", sockets: "S",
            corrupted: true, mirrored: false, unidentified: false,
        })

        function init() {
            hidden.clear()
            mods.clear()
            pane.item = null
        }

        function open() {
            for (const line of [{ text: "+10% to Fire Resistance", kind: "rune", firstOfKind: true },
                                { text: "+35 to maximum Life", kind: "explicit", firstOfKind: true },
                                { text: "+13% to Fire Resistance", kind: "explicit", firstOfKind: false }])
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

        function findNamed(item, name) {
            if (item.objectName === name)
                return item
            for (const child of item.children) {
                const found = findNamed(child, name)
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
            for (const text of ["Listing 3 of 10 · 1 exalted · 9h ago", "Foe Trail", "Hunting Shoes", "Rare · Item Level 79",
                                "Evasion Rating: 119", "Energy Shield: 38", "Requires Level 33, 26 Dex, 26 Int", "Sockets: S",
                                "rune", "explicit", "+10% to Fire Resistance", "+35 to maximum Life", "+13% to Fire Resistance",
                                "Corrupted"])
                verify(texts.includes(text), text)
            compare(texts.filter(text => text === "explicit").length, 1, "one heading per kind")
            verify(!texts.includes("Mirrored") && !texts.includes("Unidentified"))
        }

        function test_hide_asks_to_close_the_pane() {
            open()
            mouseClick(findNamed(pane.contentItem, "hideButton"))
            compare(hidden.count, 1)
        }

        function test_esc_asks_to_close_the_pane() {
            open()
            keyClick(Qt.Key_Escape)
            compare(hidden.count, 1)
        }
    }
}

import QtQuick
import QtTest
import "../../qml"
import "children.js" as Children

// The item pane on its own, on a model with the Rust PaneMods model's roles: it shows the listed
// item as the tooltip lays it out, and Hide asks to close it.
Item {
    width: 380
    height: 600

    TestTheme { id: theme }

    ListModel { id: paneMods }

    ItemPane {
        id: pane
        width: parent.width
        height: parent.height
        appTheme: theme
        item: null
        mods: paneMods
    }

    SignalSpy { id: hidden; target: pane; signalName: "hideClicked" }

    TestCase {
        name: "ItemPane"
        when: windowShown

        // An `ItemPane` (src/item_pane.rs) as the overlay parses it.
        readonly property var boots: ({
            listing: "Listing 3 of 10 · 1 exalted · 9h ago", filter_matches: "Matches 1 of your 2 mod filters", name: "Foe Trail", base: "Hunting Shoes",
            name_colour: "caution", rarity_line: "Rare · Item level 79", icon: "",
            tiles: [{ name: "Evasion Rating", value: "119", augmented: true }, { name: "Energy Shield", value: "38", augmented: false }],
            lines: ["Boots"],
            requirements: "Level 33, 26 Dex, 26 Int",
            sockets: { kind: "augment", slots: [{ name: "Lesser Desert Rune", icon: "" }, { name: "", icon: "" }] },
            sockets_summary: "1 of 2 filled",
            marks: [{ text: "Corrupted", warn: true }, { text: "Hunter", warn: false }],
        })

        function init() {
            hidden.clear()
            paneMods.clear()
            pane.item = null
        }

        function open() {
            for (const line of [{ text: "+10% to Fire Resistance", kind: "rune", firstOfKind: true, rank: "", topRank: false, range: "",
                                  matched: false, yourRoll: "" },
                                { text: "+35 to maximum Life", kind: "explicit", firstOfKind: true, rank: "P7", topRank: false, range: "30–39",
                                  matched: true, yourRoll: "52" },
                                { text: "+13% to Fire Resistance", kind: "explicit", firstOfKind: false, rank: "S1", topRank: true, range: "11–15",
                                  matched: false, yourRoll: "" }])
                paneMods.append(line)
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
                                "+13% to Fire Resistance", "Corrupted", "Hunter", "Boots", "Esc hides"])
                verify(texts.includes(text), text)
            compare(texts.filter(text => text === "explicit").length, 1, "one heading per kind")
            compare(findText(pane.contentItem, "119").color, pane.palette.highlight, "raised by the item's mods")
            compare(findText(pane.contentItem, "38").color, pane.palette.windowText)
            compare(findText(pane.contentItem, "Foe Trail").color, theme.caution, "the name in its rarity's colour")
        }

        function test_the_sockets_show_as_their_game_has_them() {
            open()
            verify(Children.named(pane.contentItem, "augment").length > 0, "PoE 2's augment sockets")
            compare(Children.named(pane.contentItem, "socket").length, 0, "no PoE 1 sockets")
            pane.item = Object.assign({}, boots, { sockets_summary: "1 socket",
                                                   sockets: { kind: "linked", columns: 2, sockets: [{ colour: { name: "Red socket", fill: "#c0392b" }, row: 0, column: 0, link: null }] } })
            compare(Children.named(pane.contentItem, "socket").length, 1, "PoE 1's linked sockets")
            compare(Children.named(pane.contentItem, "augment").length, 0)
            pane.item = Object.assign({}, boots, { sockets_summary: "", sockets: { kind: "none" } })
            compare(Children.named(pane.contentItem, "socket").length + Children.named(pane.contentItem, "augment").length, 0)
            verify(!labelTexts(pane.contentItem).includes("Sockets"), "no heading without sockets")
        }

        function test_the_top_rank_stands_out() {
            open()
            const tags = Children.named(pane.contentItem, "rankTag")
            compare(tags.map(tag => tag.text), ["", "P7", "S1"])
            verify(!tags[0].background.visible, "no tag without a rank")
            compare(tags[1].color, theme.secondaryText)
            compare(tags[2].color, pane.palette.highlight)
        }

        function test_the_items_art_shows_once_loaded_and_leaves_no_gap_when_it_fails() {
            open()
            const art = findChild(pane.contentItem, "itemArt")
            verify(!art.visible, "no art in the reply")
            pane.item = Object.assign({}, boots, { icon: Qt.resolvedUrl("item-icon.png") })
            tryCompare(art, "status", Image.Ready, 1000)
            verify(art.visible)
            pane.item = Object.assign({}, boots, { icon: Qt.resolvedUrl("no-such-icon.png") })
            tryCompare(art, "status", Image.Error, 1000)
            verify(!art.visible, "the name takes its place")
        }

        function test_hide_asks_to_close_the_pane() {
            open()
            mouseClick(findChild(pane.contentItem, "hideButton"))
            compare(hidden.count, 1)
        }

        function test_a_mod_your_filters_search_for_is_marked_with_your_roll() {
            open()
            const lines = Children.named(pane.contentItem, "modLine")
            compare(lines.map(line => line.matched), [false, true, false])
            const yours = Children.named(pane.contentItem, "yourRoll").filter(label => label.visible)
            compare(yours.map(label => label.text), ["yours 52"])
            compare(findChild(pane.contentItem, "filterMatches").text, "Matches 1 of your 2 mod filters")
            pane.item = Object.assign({}, boots, { filter_matches: "" })
            verify(!findChild(pane.contentItem, "filterMatches").visible, "no filters on, no line")
        }

        function test_a_magic_items_whole_name_takes_the_accent_without_a_base_under_it() {
            open()
            pane.item = Object.assign({}, boots, { name: "Sapphire Ring of the Seal", base: "", name_colour: "accent" })
            compare(findText(pane.contentItem, "Sapphire Ring of the Seal").color, pane.palette.highlight)
            verify(!findChild(pane.contentItem, "baseLine").visible, "the whole name is the base")
            pane.item = Object.assign({}, boots, { name_colour: "text" })
            compare(findText(pane.contentItem, "Foe Trail").color, pane.palette.windowText)
        }
    }
}

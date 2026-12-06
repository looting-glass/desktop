import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"
import "warnings.js" as Warnings

// The overlay as a whole window, on the Backend stand-in: it opens and shows a price check's
// result without warnings.
Item {
    width: 100
    height: 100

    Main { id: overlay }

    TestCase {
        name: "OverlayWindow"
        when: windowShown

        readonly property string spec: JSON.stringify({
            class: "Boots", base: "Slink Boots", category: "armour.boots", use_base: false,
            search_corrupted: "any", status: "securable", item_level: 82, corrupted: false,
            filters: [{ id: "pseudo.pseudo_total_life", label: "+52 total maximum Life", tag: "pseudo",
                        enabled: true, min: 41, max: 63 }],
        })

        function init() {
            failOnWarning(Warnings.unexpected)
        }
        function cleanup() {
            Backend.overlayVisible = false
            Listings.clear()
        }

        function test_a_result_shows() {
            Backend.overlayVisible = true
            Backend.overlayState = "loading"
            Backend.spec = spec
            Backend.title = "Havoc Stride — Slink Boots"
            Listings.append({ price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false })
            Backend.message = "Matched: 1"
            Backend.overlayState = "result"
            waitForRendering(overlay.contentItem)
            verify(overlay.visible)
            compare(Listings.count, 1)
            verify(overlay.hasSpec)
            verify(overlay.cardRect.height > 0, "the card has its height")
        }
    }
}

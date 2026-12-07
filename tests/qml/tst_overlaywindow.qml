import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"
import "warnings.js" as Warnings

// The overlay as a whole window, on the Backend stand-in: it opens and shows a price check's
// result without warnings, sends the filters' edits to Backend, and searches once per press.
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
        })
        readonly property var lifeFilter: ({
            id: "pseudo.pseudo_total_life", label: "+52 total maximum Life", tag: "pseudo", enabled: true,
            min: "41", max: "63", tier: 0, range: "", section: "Totals (pseudo stats)",
            firstInSection: true, sectionDetail: "1 of 1",
        })

        function init() {
            failOnWarning(Warnings.unexpected)
        }
        function cleanup() {
            Backend.overlayVisible = false
            Backend.overlayState = ""
            Backend.spec = ""
            Backend.check = 0
            Backend.edited = false
            Backend.specEdits = []
            Backend.searches = 0
            Listings.clear()
            SearchFilters.clear()
            SearchFilters.enabledCount = 0
        }
        // The boots' filters, as the SearchFilters model's reset gives them.
        function showFilters() {
            SearchFilters.append(lifeFilter)
            SearchFilters.enabledCount = 1
        }

        // A check of the boots whose listings are in.
        function showResult() {
            Backend.overlayVisible = true
            Backend.spec = spec
            Backend.check++
            showFilters()
            Backend.overlayState = "result"
            // The card's size, as cpp/main.cpp gives the window where it's the card (Windows), so
            // clicks land where a player's would.
            overlay.width = overlay.cardRect.width
            overlay.height = overlay.cardRect.height
            waitForRendering(overlay.contentItem)
        }
        function searchButton() { return findChild(overlay.contentItem, "searchButton") }
        function filterRow() {
            const walk = item => {
                if (item.filter !== undefined && item.boundEdited !== undefined) return item
                for (const child of item.children) {
                    const row = walk(child)
                    if (row) return row
                }
                return null
            }
            return walk(overlay.contentItem)
        }

        function test_a_result_shows() {
            Backend.overlayVisible = true
            Backend.overlayState = "loading"
            Backend.spec = spec
            showFilters()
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

        function test_search_is_lit_while_the_spec_is_edited() {
            showResult()
            verify(!searchButton().highlighted)
            Backend.edited = true
            verify(searchButton().highlighted)
        }

        function test_a_filter_click_goes_to_backend() {
            showResult()
            const row = filterRow()
            mouseClick(row, 40, row.height / 2)
            compare(Backend.specEdits, [["toggleFilter", 0]])
        }

        function test_search_pressed_during_a_search_goes_out_once_it_is_done() {
            showResult()
            Backend.overlayState = "loading"
            mouseClick(searchButton())
            verify(overlay.searchWaiting, "the press is held")
            compare(Backend.searches, 0, "not while one runs")
            Backend.edited = true
            Backend.overlayState = "result"
            compare(Backend.searches, 1, "an edit meanwhile keeps the press")
            Backend.overlayState = "loading"
            Backend.overlayState = "result"
            compare(Backend.searches, 1, "once per press")
        }

        function test_search_pressed_during_a_search_is_dropped_for_a_new_item() {
            showResult()
            Backend.overlayState = "loading"
            mouseClick(searchButton())
            verify(overlay.searchWaiting, "the press is held")
            Backend.check++
            Backend.overlayState = "result"
            compare(Backend.searches, 0, "the press was for the item before")
        }
    }
}

import QtQuick
import QtQuick.Controls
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
            stat_tolerance: 20, widened_tolerance: 40, widened: false, can_widen: true,
        })
        readonly property var lifeFilter: ({
            label: "+52 total maximum Life", tag: "", tooltip: "+52 total maximum Life", enabled: true,
            hasMin: true, hasMax: true, min: "41", max: "63", tier: 0, section: "Totals (pseudo stats)",
            firstInSection: true, sectionDetail: "1 of 1",
        })

        function init() {
            failOnWarning(Warnings.unexpected)
        }
        function cleanup() {
            Backend.overlayVisible = false
            Backend.textScale = 1
            Backend.overlayState = ""
            Backend.spec = ""
            Backend.check = 0
            Backend.edited = false
            Backend.specEdits = []
            Backend.searches = 0
            Backend.overlayWidth = 380
            Backend.placed = []
            Backend.ninja = ""
            Backend.ninjaDetail = ""
            Backend.itemPane = ""
            Backend.openListing = -1
            Backend.side = 0
            Backend.pinned = false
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
        function showResult(shownSpec = spec) {
            Backend.overlayVisible = true
            Backend.spec = shownSpec
            Backend.check++
            showFilters()
            Backend.overlayState = "result"
            // The card's size, as cpp/tool_window_overlay.cpp gives the window where it's the card
            // (Windows, or Linux off Wayland), so clicks land where a player's would.
            overlay.width = overlay.cardRect.width
            overlay.height = overlay.cardRect.height
            waitForRendering(overlay.contentItem)
        }
        // The buttons at the card's right edge, all of them inside it.
        function verifyButtonsInside() {
            for (const name of ["closeButton", "searchButton", "tradeButton"]) {
                const button = findChild(overlay.contentItem, name)
                verify(button.mapToItem(null, button.width, 0).x <= overlay.cardRect.right, name)
            }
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

        function test_the_card_stays_wide_enough_for_its_buttons() {
            // Narrower than the buttons: saved on a smaller font, or typed into config.toml.
            Backend.overlayWidth = 100
            showResult()
            verifyButtonsInside()
            compare(overlay.overlayWidth, overlay.minimumCardWidth)
        }

        function test_an_edge_drag_stops_at_what_the_buttons_need() {
            showResult()
            overlay.dragWidth(-1000)
            compare(Backend.overlayWidth, overlay.minimumCardWidth)
        }

        function test_a_move_places_the_card_at_the_width_it_shows() {
            Backend.overlayWidth = 100
            showResult()
            const header = findChild(overlay.contentItem, "closeButton").parent
            header.moved(Qt.point(5, 5))
            compare(Backend.placed, [{ corner: Qt.point(5, 5), width: overlay.overlayWidth }])
        }

        function test_long_texts_are_cut_short_rather_than_widening_the_card() {
            const long = "Cryptic Leggings of the Most Excessively Long Base Name".repeat(3)
            showResult(JSON.stringify(Object.assign(JSON.parse(spec), { base: long })))
            Backend.ninja = long
            Backend.ninjaDetail = "▲ " + long
            waitForRendering(overlay.contentItem)
            verifyButtonsInside()
            compare(overlay.overlayWidth, 380, "as set")
        }

        function test_search_is_lit_while_the_spec_is_edited() {
            showResult()
            verify(!searchButton().highlighted)
            Backend.edited = true
            verify(searchButton().highlighted)
        }

        function test_filters_waiting_for_the_first_search_light_search_and_say_so() {
            showResult()
            Backend.overlayState = "ready"
            verify(searchButton().highlighted, "nothing is searched until it's pressed")
            compare(findChild(overlay, "checkStatus").text, "Choose the filters, then Search")
            Backend.edited = true
            compare(findChild(overlay, "checkStatus").text, "Choose the filters, then Search", "no listings to have changed from")
            mouseClick(searchButton())
            compare(Backend.searches, 1, "the first search goes out at once")
        }

        function test_a_filter_click_goes_to_backend() {
            showResult()
            const row = filterRow()
            mouseClick(row, 40, row.height / 2)
            compare(Backend.specEdits, [["toggleFilter", 0]])
        }

        function test_widen_goes_to_backend_without_searching() {
            showResult()
            mouseClick(findChild(overlay, "widenOption"))
            compare(Backend.specEdits, [["toggleWidened"]])
            compare(Backend.searches, 0)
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

        function test_text_follows_the_size_chosen_in_settings() {
            showResult()
            const search = findChild(overlay, "searchButton")
            const atM = search.font.pointSize
            Backend.textScale = 1.3
            fuzzyCompare(search.font.pointSize, atM * 1.3, 1e-6)
        }

        // Tooltips are popups of the window rather than of the card, so they need the size too.
        function test_tooltips_follow_the_size_chosen_in_settings() {
            showResult()
            const settings = findChild(overlay, "settingsButton")
            const atM = settings.font.pointSize
            Backend.textScale = 1.3
            // One tooltip is shared by every control, and takes its window's font when it shows.
            settings.ToolTip.show(settings.ToolTip.text)
            const tip = settings.ToolTip.toolTip
            tryVerify(() => tip.opened)
            fuzzyCompare(tip.font.pointSize, atM * 1.3, 1e-6)
            settings.ToolTip.hide()
        }

        // The pane's JSON for the first listing, as `ItemPane` gives it.
        readonly property string itemPane: JSON.stringify({
            listing: "Listing 1 of 1 · 1 chaos · 2h ago", name: "Havoc Stride", base: "Slink Boots", name_colour: "caution",
            rarity_line: "Rare · Item level 75", icon: "", tiles: [], lines: [], requirements: "", sockets: { kind: "none" },
            sockets_summary: "", marks: [], filter_matches: "",
        })

        // Open the pane and wait until it has slid all the way out.
        function openPane() {
            Backend.itemPane = itemPane
            tryCompare(overlay, "paneWidth", overlay.paneFullWidth)
        }

        function closePane() {
            Backend.itemPane = ""
            compare(overlay.paneWidth, 0)
        }

        function test_an_open_listing_widens_the_card_by_the_pane() {
            showResult()
            // A copy: a rect read from a property follows it.
            const r = overlay.placedRect
            const before = Qt.rect(r.x, r.y, r.width, r.height)
            Backend.openListing = 0
            openPane()
            compare(overlay.placedRect.width, before.width + overlay.paneFullWidth)
            compare(overlay.placedRect.y, before.y)
            // The pane opens on the right; the overlay moves left only as far as the monitor needs.
            compare(overlay.placedRect.x, Math.min(before.x, overlay.monitorSize.width - before.width - overlay.paneFullWidth))
            closePane()
            // The unfolded filters' height arrives with the next layout pass.
            tryCompare(overlay, "placedRect", before, 1000, "closed again")
        }

        function test_the_pane_slides_out_and_closes_at_once() {
            showResult()
            Backend.itemPane = itemPane
            verify(overlay.paneWidth < overlay.paneFullWidth, "slides out rather than appearing at once")
            tryCompare(overlay, "paneWidth", overlay.paneFullWidth)
            Backend.itemPane = ""
            compare(overlay.paneWidth, 0, "closes with its listing, all of it at once")
        }

        function test_near_the_right_edge_the_overlay_slides_left_with_the_pane() {
            showResult()
            // Against the right edge, where the pane only fits with the overlay moved left.
            Backend.side = 0
            Backend.marginSide = 0
            const placed = []
            const follow = () => placed.push(overlay.placedRect.x)
            overlay.placedRectChanged.connect(follow)
            Backend.itemPane = itemPane
            tryCompare(overlay, "paneWidth", overlay.paneFullWidth)
            overlay.placedRectChanged.disconnect(follow)
            compare(overlay.placedRect.x + overlay.placedRect.width, overlay.monitorSize.width, "against the edge")
            verify(placed.length > 1, "slid over several frames: " + placed)
            verify(placed.every((x, i) => i === 0 || x <= placed[i - 1]), "always leftward: " + placed)
            closePane()
            compare(overlay.placedRect.x, overlay.cardX, "back in its place")
            Backend.marginSide = 24
        }

        function test_the_title_bar_drags_from_where_the_pane_pushed_the_overlay() {
            showResult()
            // Against the right edge, where the pane only fits with the overlay moved left.
            Backend.side = 0
            Backend.marginSide = 0
            openPane()
            verify(overlay.placedRect.x < overlay.cardX, "moved left for the pane")
            const header = findChild(overlay.contentItem, "overlayHeader")
            compare(header.corner, Qt.point(overlay.placedRect.x, overlay.placedRect.y))
            closePane()
            Backend.marginSide = 24
        }

        function test_clicking_a_listing_asks_for_its_item() {
            Listings.append({ price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false })
            showResult()
            Backend.listingClicks = []
            mouseClick(findChild(overlay.contentItem, "listingRow"))
            compare(Backend.listingClicks, [0])
        }

        function test_space_on_a_listing_opens_it_rather_than_hiding_the_overlay() {
            Listings.append({ price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false })
            showResult()
            verify(!Backend.pinned, "unpinned, where Space hides the overlay")
            Backend.listingClicks = []
            findChild(overlay.contentItem, "listingRow").forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(Backend.listingClicks, [0])
            verify(Backend.overlayVisible, "still shown")
        }

        function test_the_filters_fold_while_a_listing_is_open() {
            showResult()
            const editor = findChild(overlay.contentItem, "filterEditor")
            verify(editor.expanded)
            Backend.itemPane = itemPane
            verify(!editor.expanded, "folded beside the pane")
            Backend.itemPane = ""
            verify(editor.expanded, "unfolded again")
            editor.expanded = false
            Backend.itemPane = itemPane
            Backend.itemPane = ""
            verify(!editor.expanded, "folded before, so folded after")
        }

        function test_esc_closes_the_pane_before_the_overlay() {
            showResult()
            Backend.listingCloses = 0
            Backend.openListing = 0
            Backend.itemPane = itemPane
            keyClick(Qt.Key_Escape)
            compare(Backend.listingCloses, 1)
            verify(Backend.overlayVisible, "the overlay stays")
            Backend.itemPane = ""
            keyClick(Qt.Key_Escape)
            verify(!Backend.overlayVisible, "with the pane closed, Esc hides the overlay")
        }

        function test_space_hides_the_overlay_only_unpinned() {
            compare(overlay.hideKeys, ["Space"])
            Backend.pinned = true
            compare(overlay.hideKeys, [], "pinned: only Esc and ✕")
        }

        function test_closing_the_pane_hands_the_focus_back_to_its_listing() {
            Listings.append({ price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false })
            showResult()
            Backend.openListing = 0
            openPane()
            const hide = findChild(overlay.contentItem, "hideButton")
            hide.forceActiveFocus()
            mouseClick(hide)
            verify(findChild(overlay.contentItem, "listingRow").activeFocus, "the row it came from")
        }
    }
}

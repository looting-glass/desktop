import QtQuick
import QtTest
import "../../qml"

// Settings → Trade: loads and stores its part of the config, and says how far Widen spreads.
Item {
    width: 600
    height: 300

    TradePage { id: page; anchors.fill: parent; appTheme: TestTheme {} }

    TestCase {
        name: "TradePage"
        when: windowShown

        function test_what_is_loaded_is_stored_back() {
            const saved = { trade: { status: "securable", stat_tolerance: 15, min_from_tier: true, min_only: true, auto_search: false, max_results: 8 }, contact: "Ann" }
            page.load(saved)
            const cfg = { trade: {}, contact: "" }
            page.store(cfg)
            compare(cfg, saved)
        }

        function test_the_widen_note_says_how_far_widen_goes() {
            page.load({ trade: { status: "securable", stat_tolerance: 15, min_from_tier: false, min_only: false, auto_search: true, max_results: 8 }, contact: "" })
            compare(page.statTolerance, 15, "for Settings to ask Rust how far Widen goes")
            page.widenedTolerance = 30
            compare(findChild(page, "widenNote").text,
                    "Widen, beside Search in the overlay, doubles it when too few listings show: 15% becomes 30%.")
        }

        function test_the_widen_note_sits_right_under_the_tolerance() {
            const tolerance = findChild(page, "statTolerance")
            const note = findChild(page, "widenNote")
            const below = item => item.mapToItem(page, 0, 0).y
            verify(below(note) > below(tolerance))
            verify(below(note) < below(findChild(page, "minFromTier")), "above the tier checkbox, which goes with the tolerance")
        }

        function test_min_only_goes_with_the_tolerance_too() {
            const below = item => item.mapToItem(page, 0, 0).y
            verify(below(findChild(page, "minOnly")) > below(findChild(page, "minFromTier")), "under the tier checkbox")
            verify(below(findChild(page, "minOnly")) < below(findChild(page, "listingsShown")), "above the listings shown")
        }

        function test_each_status_is_offered_by_its_name() {
            const status = findChild(page, "listingStatus")
            compare(status.model, ["Instant buyout", "Instant buyout and in person", "Any"])
        }

        function test_the_status_box_shows_its_whole_text() {
            const box = findChild(page, "listingStatus")
            for (let i = 0; i < box.count; i++) {
                box.currentIndex = i
                verify(box.contentItem.contentWidth <= box.contentItem.width, box.currentText)
            }
        }

        function test_an_unknown_status_is_instant_buyout() {
            page.load({ trade: { status: "nonsense", stat_tolerance: 10, min_from_tier: false, min_only: false, auto_search: true, max_results: 10 }, contact: "" })
            const cfg = { trade: {}, contact: "" }
            page.store(cfg)
            compare(cfg.trade.status, "securable")
        }
    }
}

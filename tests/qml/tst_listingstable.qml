import QtQuick
import QtTest
import "../../qml"

// The overlay's listings, on a model with the Rust Listings model's roles: shown once there are
// some, with a message for a search that found none.
Item {
    width: 380
    height: 300

    TestTheme { id: theme }

    ListModel { id: listings }

    ListingsTable {
        id: table
        width: parent.width
        appTheme: theme
        listings: listings
    }

    TestCase {
        name: "ListingsTable"
        when: windowShown

        readonly property var fresh: ({ price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false })
        readonly property var stale: ({ price: "5 chaos", ilvl: 0, age: "9d", seller: "b", stale: true, corrupted: true })

        function init() {
            listings.clear()
            table.searched = false
        }

        // Fill the model as the Rust model's reset does: every row replaced at once.
        function show(rows) {
            listings.clear()
            for (const row of rows)
                listings.append(row)
        }

        function labelTexts(item) {
            let texts = item.text !== undefined && item.visible ? [item.text] : []
            for (const child of item.children)
                if (child.visible) texts = texts.concat(labelTexts(child))
            return texts
        }

        function findLabel(item, text) {
            if (item.text === text)
                return item
            for (const child of item.children) {
                const found = findLabel(child, text)
                if (found)
                    return found
            }
            return null
        }

        function test_hidden_before_a_search() {
            verify(!table.visible)
        }

        function test_a_search_with_no_listings_says_so() {
            table.searched = true
            verify(table.visible)
            const texts = labelTexts(table)
            verify(texts.includes("No listings found — try disabling some filters."))
            verify(!texts.includes("Price"), "no headings without listings")
        }

        function test_listings_show_under_their_headings() {
            show([fresh, stale])
            table.searched = true
            const texts = labelTexts(table)
            for (const text of ["Price", "Seller", "1 chaos", "75", "5 chaos", "—", "9d"])
                verify(texts.includes(text), text)
            verify(!texts.includes("No listings found — try disabling some filters."))
        }

        function test_new_listings_replace_the_old_ones() {
            show([fresh, stale])
            table.searched = true
            show([Object.assign({}, fresh, { price: "3 divine" })])
            compare(table.listings.count, 1)
            const texts = labelTexts(table)
            verify(texts.includes("3 divine"))
            verify(!texts.includes("1 chaos") && !texts.includes("5 chaos"), "nothing left of the old listings")
        }

        function test_a_stale_listing_is_faint() {
            show([fresh, stale])
            table.searched = true
            compare(findLabel(table, "5 chaos").color, theme.faintText)
            verify(findLabel(table, "1 chaos").color !== theme.faintText)
        }
    }
}

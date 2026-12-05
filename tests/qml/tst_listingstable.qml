import QtQuick
import QtTest
import "../../qml"

// The overlay's listings: shown once there are some, with a message for a search that found none.
Item {
    width: 380
    height: 300

    ListingsTable {
        id: table
        width: parent.width
        appTheme: TestTheme {}
    }

    TestCase {
        name: "ListingsTable"
        when: windowShown

        readonly property var listings: [
            { price: "1 chaos", ilvl: 75, age: "2h", seller: "a", stale: false, corrupted: false },
            { price: "5 chaos", ilvl: null, age: "9d", seller: "b", stale: true, corrupted: true },
        ]

        function init() {
            table.listings = []
            table.searched = false
        }

        function labelTexts(item) {
            let texts = item.text !== undefined && item.visible ? [item.text] : []
            for (const child of item.children)
                if (child.visible) texts = texts.concat(labelTexts(child))
            return texts
        }

        function test_hidden_before_a_search() {
            verify(!table.visible)
        }

        function test_a_search_with_no_listings_says_so() {
            table.searched = true
            verify(table.visible)
            verify(labelTexts(table).includes("No listings found — try disabling some filters."))
        }

        function test_listings_show_under_their_headings() {
            table.listings = listings
            table.searched = true
            const texts = labelTexts(table)
            for (const text of ["Price", "Seller", "1 chaos", "75", "5 chaos", "—", "9d"])
                verify(texts.includes(text), text)
            verify(!texts.includes("No listings found — try disabling some filters."))
        }
    }
}

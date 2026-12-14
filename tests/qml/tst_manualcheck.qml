import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"
import "images.js" as Images

// The manual check: item text pasted or typed, checked with the button or Ctrl+Enter.
Item {
    width: 100
    height: 100

    ManualCheck { id: manual }

    TestCase {
        name: "ManualCheck"
        when: windowShown

        readonly property string boots: "Item Class: Boots\nRarity: Rare\nHavoc Stride\nSlink Boots"

        function init() {
            Backend.checkedTexts = []
            Backend.checkError = ""
            Backend.settingsOpened = 0
            manual.show()
            waitForRendering(manual.contentItem)
            input().text = ""
        }
        function cleanup() {
            manual.hide()
            Backend.textScale = 1
        }

        function input() { return findChild(manual.contentItem, "itemText") }
        function errorLabel() { return findChild(manual.contentItem, "checkError") }
        function button(name) { return findChild(manual.contentItem, name) }

        // Beside the heading and on Check price: the app icon, from data/icons/ beside qml/.
        function test_the_app_icon_shows() {
            compare(findChild(manual.contentItem, "appIcon").status, Image.Ready)
            const onButton = Images.withSource(button("checkPrice"))
            compare(onButton.length, 1)
            compare(onButton[0].status, Image.Ready)
        }

        function test_opening_puts_the_cursor_in_the_text() {
            verify(input().activeFocus)
        }

        function test_check_price_waits_for_text() {
            verify(!button("checkPrice").enabled)
            input().text = "  "
            verify(!button("checkPrice").enabled, "spaces aren't an item")
            input().text = boots
            verify(button("checkPrice").enabled)
            mouseClick(button("checkPrice"))
            compare(Backend.checkedTexts, [boots])
        }

        function test_ctrl_enter_checks() {
            input().text = boots
            input().forceActiveFocus()
            keyClick(Qt.Key_Return, Qt.ControlModifier)
            compare(Backend.checkedTexts, [boots])
            keyClick(Qt.Key_Return)
            compare(Backend.checkedTexts.length, 1, "plain Enter is a new line")
        }

        function test_an_error_shows_until_the_text_changes() {
            Backend.checkError = "The text is not an item."
            input().text = "hello"
            mouseClick(button("checkPrice"))
            verify(errorLabel().visible)
            compare(errorLabel().text, "The text is not an item.")
            input().text = "hello!"
            verify(!errorLabel().visible)
        }

        function test_reopening_starts_without_the_error() {
            Backend.checkError = "The text is not an item."
            input().text = "hello"
            mouseClick(button("checkPrice"))
            manual.hide()
            manual.show()
            verify(!errorLabel().visible)
            compare(input().text, "hello", "the text stays, to fix and check again")
        }

        function test_clear_empties_the_text() {
            input().text = boots
            mouseClick(button("clear"))
            compare(input().text, "")
            verify(!button("clear").enabled)
        }

        function test_settings_opens_from_its_button() {
            mouseClick(button("settings"))
            compare(Backend.settingsOpened, 1)
        }

        function test_text_follows_the_size_chosen_in_settings() {
            const check = findChild(manual.contentItem, "checkPrice")
            const atM = check.font.pointSize
            Backend.textScale = 1.15
            fuzzyCompare(check.font.pointSize, atM * 1.15, 1e-6)
        }
    }
}

import QtQuick
import QtQuick.Layouts
import QtTest
import dev.lootingglass
import "../../qml"
import "warnings.js" as Warnings
import "../../qml/textScale.js" as TextScale

// Settings as a whole window, on the stand-ins of the Rust objects: it opens and shows each page
// without warnings, and Save writes the config back, the chat commands being edited with it.
Item {
    width: 100
    height: 100

    Settings { id: settings }

    TestCase {
        name: "SettingsWindow"
        when: windowShown

        // The stand-in's config, which a test may change and cleanup() puts back.
        property var defaultConfig

        function initTestCase() { defaultConfig = Backend.config }
        function init() {
            failOnWarning(Warnings.unexpected)
            Backend.savedConfigs = []
            TrayClicks.clear()
            for (const [name, title] of [["currency", "Currency"], ["manual-check", "Manual check"], ["settings", "Settings"]])
                TrayClicks.append({ name, title })
            settings.show()
            waitForRendering(settings.contentItem)
        }
        function cleanup() {
            settings.hide()
            Backend.textScale = 1
            Backend.config = defaultConfig
        }

        function test_every_page_shows() {
            for (const name of ["Game", "Trade", "Appearance", "Shortcuts", "Maps", "About"]) {
                settings.showPage(name)
                waitForRendering(settings.contentItem)
                verify(settings.listedPages.find(p => p.title === name).visible, name + " is the page shown")
            }
            settings.showAbout()
            waitForRendering(settings.contentItem)
            verify(settings.visible, "the window stays open on About")
        }

        // Loads the stand-in's config with the map check on or off, as Settings does on opening.
        function loadWithMapCheck(enabled) {
            Backend.config = Object.assign({}, Backend.config, { map_check: { enabled: enabled } })
            settings.load()
        }

        function test_the_sidebar_lists_the_pages_in_order() {
            loadWithMapCheck(true)
            compare(settings.listedPages.map(p => p.title), ["Game", "Trade", "Appearance", "Shortcuts", "Maps", "About"])
        }

        function test_maps_is_listed_only_while_the_map_check_is_on() {
            loadWithMapCheck(false)
            compare(settings.listedPages.map(p => p.title), ["Game", "Trade", "Appearance", "Shortcuts", "About"])
            loadWithMapCheck(true)
            verify(settings.listedPages.some(p => p.title === "Maps"))
        }

        function test_about_shows_with_maps_unlisted() {
            loadWithMapCheck(false)
            settings.showAbout()
            const about = settings.listedPages.find(p => p.title === "About")
            verify(about.visible, "the About page is the one shown")
        }

        function test_save_writes_the_config_back() {
            verify(settings.save())
            compare(Backend.savedConfigs.length, 1)
            const saved = JSON.parse(Backend.savedConfigs[0])
            compare(saved.poe1.league, "Standard")
            compare(saved.trade.max_results, 20)
        }

        function test_save_writes_the_chat_commands_back() {
            Backend.config = Object.assign({}, Backend.config, { chat: { commands: [{ id: "chat-1", line: "/afk" }], last_id: 1 } })
            settings.load()
            compare(ChatCommands.count, 1, "loaded from the config")
            ChatCommands.add()
            ChatCommands.setLine(1, "/oos")
            verify(settings.save())
            const saved = JSON.parse(Backend.savedConfigs[0])
            compare(saved.chat.commands, [{ id: "chat-1", line: "/afk" }, { id: "", line: "/oos" }])
            compare(saved.chat.last_id, 1, "the ids are Rust's to give")
        }

        function test_the_tray_click_chosen_on_shortcuts_is_saved() {
            Backend.config = Object.assign({}, Backend.config, { tray: { click: "settings" } })
            settings.load()
            settings.showPage("Shortcuts")
            waitForRendering(settings.contentItem)
            const trayClick = findChild(settings.contentItem, "trayClick")
            compare(trayClick.currentText, "Settings", "the saved choice")
            trayClick.forceActiveFocus()
            keyClick(Qt.Key_Up)
            compare(trayClick.currentText, "Manual check")
            verify(settings.save())
            compare(JSON.parse(Backend.savedConfigs[0]).tray.click, "manual-check")
        }

        function test_save_writes_the_text_size_chosen() {
            settings.showPage("Appearance")
            waitForRendering(settings.contentItem)
            mouseClick(findChild(settings.contentItem, "textSize-large"))
            verify(settings.save())
            compare(JSON.parse(Backend.savedConfigs[0]).appearance.text_size, "large")
        }

        // Each page's right edge at the narrowest it can be, with room to spare, is inside the
        // window: no page runs under its edge, whatever the style's button widths or the text size.
        function test_every_page_fits_the_window_data() {
            return [{ tag: "at S", scale: 0.9 }, { tag: "at M", scale: 1 }, { tag: "at XL", scale: 1.3 }]
        }
        function test_every_page_fits_the_window(data) {
            Backend.textScale = data.scale
            for (const page of settings.listedPages) {
                settings.showPage(page.title)
                waitForRendering(settings.contentItem)
                const right = page.mapToItem(settings.contentItem, page.Layout.minimumWidth, 0).x
                verify(right + 16 <= settings.width, page.title + ": ends at " + right + " in a window " + settings.width + " wide")
            }
        }

        // At the smallest it can be made, each page still has room above the footer and Save is in
        // full. Appearance with a preset is the tallest page (its variant row and theme code), and
        // its buttons' padding and tiles don't shrink with the text.
        function test_the_footer_stays_in_the_window_data() {
            return test_every_page_fits_the_window_data()
        }
        function test_the_footer_stays_in_the_window(data) {
            Backend.textScale = data.scale
            settings.show()
            settings.previewAppearance({ theme: "looting-glass", mode: "dark", colors: "", text_size: "medium" })
            settings.height = settings.minimumHeight
            const save = findChild(settings.contentItem, "saveButton")
            for (const page of settings.listedPages) {
                settings.showPage(page.title)
                waitForRendering(settings.contentItem)
                const pageBottom = page.mapToItem(settings.contentItem, 0, page.Layout.minimumHeight).y
                const saveTop = save.mapToItem(settings.contentItem, 0, 0).y
                verify(pageBottom <= saveTop, page.title + ": ends at " + pageBottom + ", under Save at " + saveTop)
                verify(saveTop + save.height <= settings.height,
                       page.title + ": Save ends at " + (saveTop + save.height) + " in a window " + settings.height + " high")
            }
        }

        // Its pages fit the size it was drawn at, so it opens at that size rather than as wide as a
        // wrapping label's one long line.
        function test_opens_at_the_size_it_was_drawn_at() {
            compare(settings.width, TextScale.pixels(760))
        }

        function test_text_follows_the_size_chosen() {
            const atM = settings.font.pointSize
            Backend.textScale = 0.9
            fuzzyCompare(settings.font.pointSize, atM * 0.9, 1e-6)
        }
    }
}

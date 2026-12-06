import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"
import "warnings.js" as Warnings

// Settings as a whole window, on the Backend stand-in: it opens and shows each page without
// warnings, and Save writes the config back.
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
            settings.show()
            waitForRendering(settings.contentItem)
        }
        function cleanup() {
            settings.hide()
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
    }
}

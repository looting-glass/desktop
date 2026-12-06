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

        function init() {
            failOnWarning(Warnings.unexpected)
            Backend.savedConfigs = []
            settings.show()
            waitForRendering(settings.contentItem)
        }
        function cleanup() { settings.hide() }

        function test_every_page_shows() {
            for (const name of ["Game", "Trade", "Appearance", "Shortcuts", "Maps", "About"]) {
                settings.showPage(name)
                waitForRendering(settings.contentItem)
            }
            settings.showAbout()
            waitForRendering(settings.contentItem)
            verify(settings.visible, "the window stays open on About")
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

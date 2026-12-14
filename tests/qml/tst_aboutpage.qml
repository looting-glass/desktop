import QtQuick
import QtTest
import "../../qml"

// Settings → About: a newer release, how this copy gets it, and the log for a bug report.
Item {
    id: root
    width: 600
    height: 500

    AboutPage {
        id: page
        anchors.fill: parent
        appTheme: TestTheme {}
        version: "0.12.0"
    }

    SignalSpy { id: installs; target: page; signalName: "installClicked" }
    SignalSpy { id: restarts; target: page; signalName: "restartClicked" }
    SignalSpy { id: checks; target: page; signalName: "checkClicked" }

    TestCase {
        property color startLink

        name: "AboutPage"
        when: windowShown

        function initTestCase() {
            startLink = root.palette.link
        }

        function init() {
            root.palette.link = startLink
            page.updateVersion = ""
            page.updateMode = "install"
            page.updateReady = false
            page.updateBusy = false
            for (const spy of [installs, restarts, checks]) spy.clear()
        }

        function test_no_notice_while_up_to_date() {
            verify(!findChild(page, "updateNotice").visible)
            mouseClick(findChild(page, "checkButton"))
            compare(checks.count, 1)
        }

        function test_install_then_restart() {
            page.updateVersion = "0.13.0"
            waitForRendering(page)
            const install = findChild(page, "installButton")
            verify(install.visible)
            mouseClick(install)
            compare(installs.count, 1)
            page.updateReady = true
            waitForRendering(page)
            verify(!install.visible)
            mouseClick(findChild(page, "restartButton"))
            compare(restarts.count, 1)
        }

        function test_no_install_where_it_cant_update_itself_data() {
            return [
                { tag: "package", mode: "package", how: "Update it with your package manager." },
                { tag: "manual", mode: "manual", how: "Download it from the release page." },
            ]
        }
        function test_no_install_where_it_cant_update_itself(data) {
            page.updateVersion = "0.13.0"
            page.updateMode = data.mode
            verify(!findChild(page, "installButton").visible)
            compare(findChild(page, "updateHow").text, data.how)
        }

        // The theme sets each window's palette, not the application's, so the notes' links take
        // their colour from it.
        function test_note_links_take_the_palette_link_colour() {
            page.updateVersion = "0.13.0"
            page.updateNotes = '<a href="https://example.invalid">#99</a>'
            const notes = findChild(page, "updateNotes")
            root.palette.link = "#ff0000"
            compare(notes.linkColor, root.palette.link)
            root.palette.link = "#00ff00"
            compare(notes.linkColor, root.palette.link)
            waitForRendering(notes)
            compare(notes.linkAt(notes.contentWidth / 2, notes.contentHeight / 2), "https://example.invalid")
        }

        function test_busy_checks_wait() {
            page.updateBusy = true
            verify(!findChild(page, "checkButton").enabled)
        }

        function test_the_log_folder_opens_for_a_bug_report() {
            const opened = []
            page.openUrl = url => opened.push(url)
            page.logFolderUrl = ""
            verify(!findChild(page, "logButton").visible, "left out without a folder")
            page.logFolderUrl = "file:///home/me/.config/lootingglass/"
            const button = findChild(page, "logButton")
            verify(button.visible)
            mouseClick(button)
            compare(opened, ["file:///home/me/.config/lootingglass/"])
        }

        function test_the_setting_is_loaded_and_stored() {
            page.load({ updates: { check: false } })
            const cfg = { updates: { check: true } }
            page.store(cfg)
            verify(!cfg.updates.check)
        }
    }
}

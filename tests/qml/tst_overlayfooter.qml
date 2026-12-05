import QtQuick
import QtTest
import "../../qml"

// The overlay's last line: the version, and a newer release to click.
Item {
    width: 380
    height: 30

    OverlayFooter {
        id: footer
        width: parent.width
        appTheme: TestTheme {}
        version: "0.12.0"
    }

    SignalSpy { id: updates; target: footer; signalName: "updateClicked" }

    TestCase {
        name: "OverlayFooter"
        when: windowShown

        function test_a_newer_release_shows_and_opens_about() {
            const link = findChild(footer, "updateLink")
            verify(!link.visible)
            footer.updateVersion = "0.13.0"
            verify(link.visible)
            compare(link.text, " · 0.13.0 available")
            mouseClick(link)
            compare(updates.count, 1)
        }
    }
}

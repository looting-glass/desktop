import QtQuick
import QtTest
import "../../qml"

// The overlay's link buttons (poedb or wiki, Trade, Exchange): a page opens only once there's a link.
Item {
    width: 200
    height: 40

    // Stands in for the window's AppTheme: the button takes only these.
    QtObject {
        id: looks
        property color secondaryText: "gray"
        property bool desktopIcons: false
    }

    LinkButton {
        id: link
        property var opened: []
        anchors.fill: parent
        appTheme: looks
        label: "Trade"
        openUrl: url => opened = opened.concat([url])
    }

    TestCase {
        name: "LinkButton"
        when: windowShown

        function init() {
            link.opened = []
            link.url = ""
        }

        function test_a_click_without_a_link_opens_nothing() {
            mouseClick(link)
            compare(link.opened, [], "nothing to open yet")
            verify(link.enabled, "it stays enabled, so Breeze doesn't repaint it (#95)")
            verify(!link.hoverEnabled, "and has no hover highlight")
        }

        function test_a_click_opens_the_link() {
            link.url = "https://www.pathofexile.com/trade/search/Standard/abc"
            mouseClick(link)
            compare(link.opened, ["https://www.pathofexile.com/trade/search/Standard/abc"])
            verify(link.hoverEnabled)
        }
    }
}

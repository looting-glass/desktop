pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts

// Opens a page in the browser: text first, then a small "opens externally" icon with a tight gap.
// Dimmed and inactive until there's a link (ResultButton says why).
ResultButton {
    id: linkBtn
    property string url
    // How the link is opened; a test puts its own in place of the browser.
    property var openUrl: url => Qt.openUrlExternally(url)
    ready: url !== ""
    notReadyDescription: "No link yet"
    // The icon's own margin makes up the rest.
    rightPadding: 10
    onTriggered: openUrl(url)
    contentItem: RowLayout {
        spacing: 4
        Label { text: linkBtn.label; color: linkBtn.labelColor }
        IconImage {
            name: linkBtn.appTheme.desktopIcons ? "external-link-symbolic" : ""
            source: "qrc:/lootingglass/icons/external-link.svg"
            color: linkBtn.labelColor
            sourceSize: Qt.size(14, 14)
            Layout.preferredWidth: 14
            Layout.preferredHeight: 14
        }
    }
}

import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts

// Opens a page in the browser: text first, then a small "opens externally" icon with a tight gap.
// While there's no link yet it stays enabled and on screen, dimmed, and a click does nothing: the
// Breeze style repaints a button with a new palette on every `enabled` or `visible` change, and
// each repaint leaves a picture in Qt's pixmap cache that's never used again: one per price check,
// until the cache reaches its 10 MB limit (#95).
Button {
    id: linkBtn
    // The window's AppTheme, for the dimmed label and its icon set.
    required property var appTheme
    property string url
    // Not `text`: the Breeze style would paint that itself, on top of the label below.
    property string label
    // How the link is opened; a test puts its own in place of the browser.
    property var openUrl: url => Qt.openUrlExternally(url)
    readonly property bool hasLink: url !== ""
    readonly property color labelColor: hasLink ? palette.buttonText : appTheme.secondaryText
    focusPolicy: Qt.NoFocus
    // No hover highlight on a button that does nothing yet; a screen reader says why.
    hoverEnabled: hasLink
    Accessible.description: hasLink ? "" : "No link yet"
    // The Breeze style doesn't pad a custom contentItem; add normal button padding.
    leftPadding: 12
    rightPadding: 10
    onClicked: if (hasLink) openUrl(url)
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

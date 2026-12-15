import QtQuick
import QtQuick.Layouts

// An item's art from GGG's image server, through the ItemIcons provider (cpp/item_icons.h), fitted
// into a square: list size by default, bigger for the item pane. Loaded in the background; Qt's
// image cache keeps it, so reopening a list or an item doesn't fetch it again.
Image {
    // Where the icon is, or "" for an item without one.
    required property string url
    // The square it's fitted into, in pixels.
    property int size: 24

    source: url !== "" ? "image://item-icons/" + url : ""
    width: size
    height: size
    Layout.preferredWidth: size
    Layout.preferredHeight: size
    // Sharp on a high-density screen.
    sourceSize: Qt.size(2 * size, 2 * size)
    fillMode: Image.PreserveAspectFit
    asynchronous: true
}

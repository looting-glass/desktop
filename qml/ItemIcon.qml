import QtQuick
import QtQuick.Layouts

// An exchange item's icon from GGG's image server, at list size, through the ItemIcons provider
// (cpp/item_icons.h). Loaded in the background; Qt's image cache keeps it, so reopening a list
// doesn't fetch it again.
Image {
    // Where the icon is, or "" for an item without one.
    required property string url

    source: url !== "" ? "image://item-icons/" + url : ""
    width: 24
    height: 24
    Layout.preferredWidth: 24
    Layout.preferredHeight: 24
    sourceSize: Qt.size(48, 48)
    fillMode: Image.PreserveAspectFit
    asynchronous: true
}

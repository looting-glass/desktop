pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts

// An exchange item's icon from GGG's image server, at list size. Loaded in the background;
// Qt's image cache keeps it, so reopening a list doesn't fetch it again.
Image {
    width: 24
    height: 24
    Layout.preferredWidth: 24
    Layout.preferredHeight: 24
    sourceSize: Qt.size(48, 48)
    fillMode: Image.PreserveAspectFit
    asynchronous: true
}

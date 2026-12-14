import QtQuick
import QtQuick.Controls
import "textScale.js" as TextScale

// A window of the app's own (Settings, the manual check, the currency window): its controls in the
// desktop's font at the text size chosen in Settings, and its size given as at the 10-point font
// the layouts were drawn with, scaled like the text so it fits at any text size.
ApplicationWindow {
    required property size sizeAtTen
    required property size minimumSizeAtTen
    // What the content needs at the least, where that's more than `minimumSizeAtTen` scaled: the
    // text scales, but the style's padding, icons and fixed sizes don't, and a style may draw
    // wider (Breeze's buttons) than the layouts were drawn for.
    property size contentMinimumSize: Qt.size(0, 0)

    font.pointSize: TextScale.points(10)
    width: Math.max(TextScale.pixels(sizeAtTen.width), minimumWidth)
    height: Math.max(TextScale.pixels(sizeAtTen.height), minimumHeight)
    minimumWidth: Math.max(TextScale.pixels(minimumSizeAtTen.width), Math.ceil(contentMinimumSize.width))
    minimumHeight: Math.max(TextScale.pixels(minimumSizeAtTen.height), Math.ceil(contentMinimumSize.height))
}

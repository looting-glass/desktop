import QtQuick
import QtQuick.Controls
import "textScale.js" as TextScale

// A window of the app's own (Settings, the manual check, the currency window): its controls in the
// desktop's font at the text size chosen in Settings, and its size given as at the 10-point font
// the layouts were drawn with, scaled like the text so it fits at any text size.
ApplicationWindow {
    required property size sizeAtTen
    required property size minimumSizeAtTen
    // The width the content needs, where that's more than `minimumSizeAtTen` scaled: a page that
    // the style draws wider (Breeze's buttons) than the layouts were drawn for.
    property real contentMinimumWidth: 0

    font.pointSize: TextScale.points(10)
    width: Math.max(TextScale.pixels(sizeAtTen.width), minimumWidth)
    height: TextScale.pixels(sizeAtTen.height)
    minimumWidth: Math.max(TextScale.pixels(minimumSizeAtTen.width), Math.ceil(contentMinimumWidth))
    minimumHeight: TextScale.pixels(minimumSizeAtTen.height)
}

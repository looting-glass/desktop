import QtQuick
import QtQuick.Controls
import "textScale.js" as TextScale

// A window of the app's own (Settings, the manual check, the currency window): its controls in the
// desktop's font at the text size chosen in Settings, and its size given as at the 10-point font
// the layouts were drawn with, scaled like the text so it fits at any text size.
ApplicationWindow {
    required property size sizeAtTen
    required property size minimumSizeAtTen

    font.pointSize: TextScale.points(10)
    width: TextScale.pixels(sizeAtTen.width)
    height: TextScale.pixels(sizeAtTen.height)
    minimumWidth: TextScale.pixels(minimumSizeAtTen.width)
    minimumHeight: TextScale.pixels(minimumSizeAtTen.height)
}

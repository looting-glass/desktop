import QtQuick
import QtTest
import "../../qml/textScale.js" as TextScale

// Sizes given at a 10-point font follow the font in use.
TestCase {
    name: "TextScale"

    readonly property real font: Qt.application.font.pointSize

    function test_points_keep_their_share_of_the_font() {
        compare(TextScale.points(10), font)
        fuzzyCompare(TextScale.points(8), font * 0.8, 1e-9)
    }

    function test_pixels_scale_and_stay_whole() {
        const width = TextScale.pixels(120)
        compare(width, Math.round(120 * font / 10))
        compare(width % 1, 0, "layouts get whole pixels")
    }
}

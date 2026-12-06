import QtQuick
import QtTest
import "../../qml/textScale.js" as TextScale

// Sizes given at a 10-point font, scaled to the font in use.
TestCase {
    name: "TextScale"

    function test_scaled_data() {
        return [
            { tag: "KDE's 10 points: as drawn", atTen: 8, font: 10, size: 8 },
            { tag: "Windows' 9 points", atTen: 120, font: 9, size: 108 },
            { tag: "a larger 12 points", atTen: 56, font: 12, size: 67.2 },
        ]
    }
    function test_scaled(data) {
        fuzzyCompare(TextScale.scaled(data.atTen, data.font), data.size, 1e-9)
    }

    function test_a_font_set_in_pixels_has_its_size_in_points() {
        compare(TextScale.pointsOf(Qt.font({ family: "Sans", pixelSize: 16 })), 12)
        compare(TextScale.pointsOf(Qt.font({ family: "Sans", pointSize: 9 })), 9)
    }

    function test_text_never_gets_smaller_than_the_smallest() {
        verify(TextScale.points(1) >= TextScale.smallest)
    }

    function test_pixels_stay_whole() {
        compare(TextScale.pixels(121) % 1, 0)
    }
}

import QtQuick
import QtQuick.Controls
import QtTest
import dev.lootingglass
import "../../qml/textScale.js" as TextScale

// Sizes given at a 10-point font, scaled to the font in use and the text size chosen in Settings.
TestCase {
    name: "TextScale"

    Label { id: label; text: "Kaom's Heart"; font.pointSize: TextScale.points(10) }
    Label { id: column; text: "Price"; width: TextScale.pixels(120) }

    function cleanup() {
        Backend.textScale = 1
    }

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

    function test_text_and_columns_follow_the_size_chosen_without_a_restart() {
        const atM = [label.font.pointSize, column.width]
        Backend.textScale = 1.3
        fuzzyCompare(label.font.pointSize, atM[0] * 1.3, 1e-6)
        compare(column.width, Math.round(atM[1] * 1.3))
    }
}

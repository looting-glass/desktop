import QtQuick
import QtTest
import "../../qml/colors.js" as Colors

// A theme colour faded for tints and stripes keeps its hue and takes the new opacity.
TestCase {
    name: "Colors"

    function test_fade_keeps_the_colour_and_sets_its_opacity() {
        const faded = Colors.fade(Qt.color("#e8833a"), 0.18)
        compare(faded, Qt.rgba(0xe8 / 255, 0x83 / 255, 0x3a / 255, 0.18))
    }

    function test_fade_replaces_an_opacity_it_already_had() {
        compare(Colors.fade(Qt.rgba(1, 0, 0, 0.5), 1).a, 1)
    }
}

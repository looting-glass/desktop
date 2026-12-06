import QtQuick
import QtTest
import "../../qml/icons.js" as Icons

// The bundled icons load from the checkout here as they do from the app's resources.
Item {
    width: 32
    height: 32

    Image {
        id: icon
        sourceSize: Qt.size(16, 16)
    }

    TestCase {
        name: "Icons"

        function test_a_bundled_icon_loads() {
            icon.source = Icons.url("close")
            tryCompare(icon, "status", Image.Ready)
        }

        function test_the_app_icon_loads() {
            icon.source = Icons.app
            tryCompare(icon, "status", Image.Ready)
        }
    }
}

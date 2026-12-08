import QtQuick
import QtTest
import "../../qml"

// An exchange item's icon, loaded through the ItemIcons image provider (cpp/item_icons.h) from its
// URL: GGG's image server in the app, a file here.
Item {
    width: 200
    height: 100

    Row {
        ItemIcon { id: loaded; url: Qt.resolvedUrl("item-icon.png") }
        ItemIcon { id: none; url: "" }
        ItemIcon { id: missing; url: Qt.resolvedUrl("no-such-icon.png") }
    }

    TestCase {
        name: "ItemIcon"
        when: windowShown

        function test_loads_the_icon_at_list_size() {
            verify(loaded.source.toString().startsWith("image://item-icons/"), loaded.source.toString())
            tryCompare(loaded, "status", Image.Ready, 1000)
            // The fixture is 64 px; the list asks for 48 (24 at twice the pixels for sharp scaling).
            compare(loaded.implicitWidth, 48)
            compare(loaded.implicitHeight, 48)
        }

        function test_an_item_without_an_icon_loads_nothing() {
            compare(none.source.toString(), "")
            compare(none.status, Image.Null)
        }

        function test_an_icon_that_does_not_load_is_an_error() {
            tryCompare(missing, "status", Image.Error, 1000)
        }
    }
}

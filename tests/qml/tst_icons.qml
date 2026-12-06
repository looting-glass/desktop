import QtQuick
import QtTest
import "../../qml"

// The bundled icons: components name them relative to their own file ("icons/close.svg"), and they
// load here from the checkout as they do in the app from the QML module's resources.
Item {
    width: 300
    height: 200

    TestTheme { id: testTheme }

    Column {
        id: components
        SectionHeader { appTheme: testTheme; title: "Mods"; width: 300 }
        SearchOption { faintText: "gray"; accent: "blue"; bar: "blue"; text: "Corrupted: any"; cycles: true; on: false }
        SearchOption { faintText: "gray"; accent: "blue"; bar: "blue"; text: "Base"; on: true }
        LgCheckBox { text: "Check for updates"; checked: true }
        LinkButton { appTheme: testTheme; label: "Trade"; url: "https://example.com" }
    }

    TestCase {
        name: "Icons"
        when: windowShown

        // Every image in `item` that has a source: icons, whether drawn by a control or by us.
        function images(item) {
            const found = []
            const walk = it => {
                if (it.status !== undefined && it.source !== undefined && it.source.toString() !== "")
                    found.push(it)
                for (const child of it.children) walk(child)
            }
            walk(item)
            return found
        }

        function test_the_components_icons_load() {
            const icons = images(components)
            verify(icons.length >= 5, "each component draws its icon")
            for (const icon of icons)
                tryCompare(icon, "status", Image.Ready, 1000, icon.source.toString())
        }
    }
}

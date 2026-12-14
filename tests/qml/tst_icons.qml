import QtQuick
import QtTest
import "../../qml"
import "images.js" as Images

// The bundled icons: components load them from the BundledSvgs image provider (cpp/bundled_svgs.h),
// here from the checkout as in the app from the QML module's resources. Both ways a component draws
// one are covered: an IconImage of its own, and a control's icon.source.
Item {
    width: 400
    height: 300

    TestTheme { id: testTheme }

    Column {
        SectionHeader { id: sectionHeader; appTheme: testTheme; title: "Mods"; width: 300 }
        SearchOption { id: searchOption; faintText: "gray"; accent: "blue"; bar: "blue"; text: "Corrupted: any"; mark: SearchOption.Mark.Cycle; on: false }
        LgCheckBox { id: checkBox; text: "Check for updates"; checked: true }
        LinkButton { id: linkButton; appTheme: testTheme; label: "Trade"; url: "https://example.com" }
        ResultActions { id: resultActions; appTheme: testTheme; width: 400 }
    }

    TestCase {
        name: "Icons"
        when: windowShown

        function test_icons_load_data() {
            return [
                { tag: "an IconImage of its own (SectionHeader)", component: sectionHeader },
                { tag: "an IconImage of its own (SearchOption)", component: searchOption },
                { tag: "a checkbox indicator (LgCheckBox)", component: checkBox },
                { tag: "a link button (LinkButton)", component: linkButton },
                { tag: "a control's icon.source (ResultActions' Search)", component: resultActions },
            ]
        }

        function test_icons_load(data) {
            const icons = Images.withSource(data.component)
            verify(icons.length > 0, "it draws an icon")
            for (const icon of icons) {
                // A file URL would load every installed image format plugin (cpp/bundled_svgs.h).
                verify(icon.source.toString().startsWith("image://bundled/"), icon.source.toString())
                tryCompare(icon, "status", Image.Ready, 1000, icon.source.toString())
            }
        }
    }
}

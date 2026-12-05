import QtQuick
import QtTest
import "../../qml"

// Hyprland's file of binds in Settings → Shortcuts: where it goes, set up with a click, then the
// line for the user's config until Hyprland loads it.
Item {
    width: 600
    height: 200

    // Stands in for the window's AppTheme.
    QtObject {
        id: looks
        property color caution: "orange"
        property color secondaryText: "gray"
    }

    property var copied: []

    ShortcutFileBox {
        id: box
        width: parent.width
        appTheme: looks
        copyText: text => copied.push(text)
    }

    SignalSpy { id: uses; target: box; signalName: "useFile" }

    TestCase {
        name: "ShortcutFileBox"
        when: windowShown

        function init() {
            box.file = { path: "~/.config/hypr/lootingglass.lua", set_up: false, source_line: "", bound_elsewhere: "" }
            uses.clear()
            copied = []
        }

        function test_the_suggested_place_is_used_as_it_is() {
            const path = findChild(box, "pathField")
            verify(path.visible)
            compare(path.text, "~/.config/hypr/lootingglass.lua")
            mouseClick(findChild(box, "useButton"))
            compare(uses.count, 1)
            compare(uses.signalArguments[0][0], "~/.config/hypr/lootingglass.lua")
        }

        function test_another_place_can_be_typed() {
            const path = findChild(box, "pathField")
            path.forceActiveFocus()
            path.selectAll()
            keyClick(Qt.Key_Delete)
            for (const c of "~/x.lua")
                keyClick(c)
            mouseClick(findChild(box, "useButton"))
            compare(uses.signalArguments[0][0], "~/x.lua")
        }

        function test_once_set_up_the_source_line_is_offered_to_copy() {
            box.file = { path: "~/.config/hypr/lootingglass.lua", set_up: true, source_line: 'require("lootingglass")', bound_elsewhere: "" }
            verify(!findChild(box, "pathField").visible, "the place is chosen")
            const line = findChild(box, "sourceLine")
            verify(box.lineMissing && line.visible)
            compare(line.text, 'require("lootingglass")')
            mouseClick(findChild(box, "copyButton"))
            compare(copied, ['require("lootingglass")'])
        }

        function test_nothing_to_add_once_hyprland_loads_it() {
            box.file = { path: "~/.config/hypr/lootingglass.lua", set_up: true, source_line: "", bound_elsewhere: "" }
            verify(!box.lineMissing)
            verify(!findChild(box, "pathField").visible)
        }

        function test_binds_elsewhere_are_warned_about_before_and_after() {
            const warning = findChild(box, "boundElsewhere")
            verify(!warning.visible)
            box.file = { path: "~/x.lua", set_up: false, source_line: "", bound_elsewhere: "Your Hyprland config also binds Currency prices." }
            verify(warning.visible)
            box.file = { path: "~/x.lua", set_up: true, source_line: "", bound_elsewhere: "Your Hyprland config also binds Currency prices." }
            verify(warning.visible)
        }
    }
}

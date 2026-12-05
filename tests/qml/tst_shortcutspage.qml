import QtQuick
import QtTest
import "../../qml"

// Settings → Shortcuts: sections that fold away, and the player's own chat commands.
Item {
    width: 700
    height: 600

    function sampleList() {
        return {
            editable_here: true, game_only: true, file: null, error: "",
            bind_help: { text: "Click a shortcut's keys to change them.", snippet: "", desktop_editor: false },
            rows: [
                { id: "price-check", section: "price-check", description: "Price check", line: "", only_in: "", in_game: true, keys: "Ctrl+D", own: false },
                { id: "settings", section: "windows", description: "Open Settings", line: "", only_in: "", in_game: false, keys: "", own: false },
                { id: "hideout", section: "chat-commands", description: "Go to your hideout", line: "/hideout", only_in: "", in_game: true, keys: "F5", own: false },
                { id: "own-1", section: "chat-commands", description: "/afk", line: "/afk", only_in: "", in_game: true, keys: "F7", own: true },
            ],
        }
    }

    ShortcutEdits { id: edits; mode: "record" }

    ShortcutsPage {
        id: page
        anchors.fill: parent
        appTheme: TestTheme {}
        edits: edits
        shortcutList: sampleList()
    }

    TestCase {
        name: "ShortcutsPage"
        when: windowShown

        function init() {
            page.folded = {}
            page.commands = [{ id: "own-1", line: "/afk" }]
            page.error = ""
            waitForRendering(page)
        }

        // The visible items under `item`, in order. A ScrollView's content hangs under its
        // contentItem, which `children` doesn't list.
        function shownItems(item) {
            let items = [item]
            const children = item.contentItem && !item.children.includes(item.contentItem)
                ? item.children.concat([item.contentItem]) : item.children
            for (const child of children)
                if (child.visible) items = items.concat(shownItems(child))
            return items
        }
        function visibleTexts() {
            return shownItems(page).filter(i => typeof i.text === "string").map(i => i.text)
        }
        function shown(name) {
            return shownItems(page).filter(i => i.objectName === name)
        }
        function commandFields() { return shown("commandLine") }
        function header(title) {
            return shownItems(page).find(i => i.title === title && i.folded !== undefined)
        }

        function test_sections_fold_away() {
            verify(visibleTexts().includes("Open Settings"))
            mouseClick(header("Windows"))
            waitForRendering(page)
            verify(!visibleTexts().includes("Open Settings"))
            verify(visibleTexts().includes("Price check"), "the other sections stay")
        }

        function test_own_commands_are_listed_apart() {
            compare(commandFields().length, 1)
            compare(commandFields()[0].text, "/afk")
            verify(visibleTexts().includes("Go to your hideout"), "built-in commands are listed")
            compare(visibleTexts().filter(t => t === "/afk").length, 1, "an own command isn't listed again with them")
        }

        function test_a_new_command_waits_for_save_to_get_keys() {
            mouseClick(shown("addCommand")[0])
            waitForRendering(page)
            compare(page.commands.length, 2)
            compare(page.commands[1].id, "")
            verify(visibleTexts().includes("Save, then set its keys"))
        }

        function test_typing_a_line_keeps_it_and_the_focus() {
            mouseClick(shown("addCommand")[0])
            waitForRendering(page)
            const field = commandFields()[1]
            mouseClick(field)
            for (const key of [Qt.Key_Slash, Qt.Key_O, Qt.Key_O, Qt.Key_S]) keyClick(key)
            compare(page.commands[1].line, "/oos")
            verify(commandFields()[1].activeFocus)
        }

        function test_a_command_can_be_deleted() {
            page.addCommand()
            page.setCommandLine(1, "/remaining")
            waitForRendering(page)
            // Its left edge: the scroll bar can lie over the right one.
            mouseClick(shown("deleteCommand")[0], 2, 10)
            compare(page.commands, [{ id: "", line: "/remaining" }])
            waitForRendering(page)
            compare(commandFields().map(f => f.text), ["/remaining"])
        }

        function test_an_error_shows() {
            page.error = "Ctrl+D is taken by Spectacle"
            waitForRendering(page)
            verify(visibleTexts().includes("Ctrl+D is taken by Spectacle"))
        }
    }
}

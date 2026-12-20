import QtQuick
import QtTest
import dev.lootingglass
import "../../qml"

// Settings → Shortcuts on the stand-ins of the ShortcutRows and ChatCommands models: the window a
// click on the tray icon opens, sections that fold away and show only their own shortcuts, and the
// player's own chat commands, edited in place.
Item {
    width: 700
    height: 600

    // The rows ShortcutRows gives, one of them the own command chat-1.
    readonly property var sampleRows: [
        { id: "price-check", section: "price-check", description: "Price check", line: "", onlyIn: "", inGame: true, keys: "Ctrl+D", own: false },
        { id: "settings", section: "windows", description: "Open Settings", line: "", onlyIn: "", inGame: false, keys: "", own: false },
        { id: "hideout", section: "chat-commands", description: "Go to your hideout", line: "/hideout", onlyIn: "", inGame: true, keys: "F5", own: false },
        { id: "kingsmarch", section: "chat-commands", description: "Go to Kingsmarch", line: "/kingsmarch", onlyIn: "PoE 1", inGame: true, keys: "", own: false },
        { id: "chat-1", section: "chat-commands", description: "/afk", line: "", onlyIn: "", inGame: true, keys: "F7", own: true },
    ]

    ShortcutEdits { id: edits; mode: "record" }

    ShortcutsPage {
        id: page
        anchors.fill: parent
        appTheme: TestTheme {}
        edits: edits
        shortcuts: ShortcutRows
        commands: ChatCommands
        // A list like the TrayClicks model's, with a window Rust might add, so the box shows the list
        // it's given.
        trayClicks: ListModel {
            ListElement { name: "currency"; title: "Currency" }
            ListElement { name: "manual-check"; title: "Manual check" }
            ListElement { name: "settings"; title: "Settings" }
            ListElement { name: "map-check"; title: "Map check" }
        }
    }

    TestCase {
        name: "ShortcutsPage"
        when: windowShown

        function init() {
            ShortcutRows.clear()
            for (const row of sampleRows)
                ShortcutRows.append(row)
            ShortcutRows.gameOnly = true
            ShortcutRows.bindHelp = JSON.stringify({ text: "Click a shortcut's keys to change them.", snippet: "", desktop_editor: false })
            ShortcutRows.error = ""
            ChatCommands.clear()
            ChatCommands.append({ id: "chat-1", line: "/afk", keys: "F7" })
            edits.mode = "record"
            edits.discardRecorded()
            page.folded = {}
            page.error = ""
            page.load({ tray: { click: "currency" } })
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
        // The texts shown under the header titled `title`, up to the next header.
        function sectionTexts(title) {
            const items = shownItems(page)
            const start = items.indexOf(header(title))
            const next = items.findIndex((i, n) => n > start && i.title !== undefined && i.folded !== undefined)
            return items.slice(start + 1, next < 0 ? undefined : next).filter(i => typeof i.text === "string").map(i => i.text)
        }
        // The keys shown for shortcut `id`.
        function boundKeys(id) {
            return shownItems(page).find(i => i.shortcutId === id && i.keys !== undefined)
        }

        function test_the_tray_click_is_under_general_and_the_keys_under_keyboard_shortcuts() {
            const items = shownItems(page)
            const at = text => items.findIndex(i => i.text === text)
            const order = [at("General"), items.indexOf(shown("trayClick")[0]), at("Keyboard shortcuts"), items.indexOf(header("Price check"))]
            verify(order.every(i => i >= 0), order)
            compare(order.slice().sort((a, b) => a - b), order)
        }

        function test_the_tray_click_offers_the_windows_rust_gives() {
            const trayClick = shown("trayClick")[0]
            compare(trayClick.count, 4)
            page.load({ tray: { click: "map-check" } })
            compare(trayClick.currentText, "Map check")
        }

        function test_the_tray_click_shows_the_saved_choice_and_stores_the_one_picked() {
            const trayClick = shown("trayClick")[0]
            compare(trayClick.currentText, "Currency", "the saved choice")
            mouseClick(trayClick)
            tryVerify(() => trayClick.popup.opened)
            mouseClick(trayClick.popup.contentItem.itemAtIndex(2))
            tryVerify(() => !trayClick.popup.opened)
            const cfg = { tray: { click: "currency" } }
            page.store(cfg)
            compare(cfg.tray.click, "settings")
        }

        function test_each_section_shows_only_its_shortcuts() {
            const priceCheck = sectionTexts("Price check")
            verify(priceCheck.includes("Price check") && !priceCheck.includes("Open Settings"), priceCheck)
            const windows = sectionTexts("Windows")
            verify(windows.includes("Open Settings") && !windows.includes("Price check"), windows)
            const chat = sectionTexts("Chat commands")
            verify(chat.includes("Go to your hideout") && chat.includes("PoE 1"), chat)
            verify(!chat.includes("Open Settings") && !chat.includes("Price check"), chat)
        }

        function test_sections_fold_away() {
            verify(visibleTexts().includes("Open Settings"))
            mouseClick(header("Windows"))
            waitForRendering(page)
            verify(!visibleTexts().includes("Open Settings"))
            verify(visibleTexts().includes("Price check"), "the other sections stay")
            mouseClick(header("Chat commands"))
            waitForRendering(page)
            compare(commandFields().length, 0, "the own commands fold with their section")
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
            compare(ChatCommands.count, 2)
            compare(ChatCommands.get(1).id, "")
            verify(visibleTexts().includes("Save, then set its keys"))
        }

        function test_typing_a_line_keeps_it_and_the_focus() {
            mouseClick(shown("addCommand")[0])
            waitForRendering(page)
            const field = commandFields()[1]
            mouseClick(field)
            for (const key of [Qt.Key_Slash, Qt.Key_O, Qt.Key_O, Qt.Key_S]) keyClick(key)
            compare(ChatCommands.get(1).line, "/oos")
            verify(commandFields()[1].activeFocus)
        }

        function test_a_line_keeps_the_focus_while_other_commands_come_and_go() {
            const field = commandFields()[0]
            mouseClick(field)
            keyClick(Qt.Key_Space)
            ChatCommands.add()
            waitForRendering(page)
            compare(commandFields().length, 2)
            verify(commandFields()[0] === field && field.activeFocus, "added after it")
            ChatCommands.remove(1)
            waitForRendering(page)
            compare(commandFields().length, 1)
            verify(commandFields()[0] === field && field.activeFocus, "removed after it")
            keyClick(Qt.Key_X)
            compare(ChatCommands.get(0).line, "/afk x")
        }

        function test_deleting_a_command_removes_its_row_alone() {
            ChatCommands.add()
            ChatCommands.setLine(1, "/remaining")
            waitForRendering(page)
            const remaining = commandFields()[1]
            // Its left edge: the scroll bar can lie over the right one.
            mouseClick(shown("deleteCommand")[0], 2, 10)
            compare(ChatCommands.commands(), JSON.stringify([{ id: "", line: "/remaining" }]))
            waitForRendering(page)
            compare(commandFields().map(f => f.text), ["/remaining"])
            verify(commandFields()[0] === remaining, "the other command keeps its field")
        }

        function test_recorded_keys_show_on_their_row() {
            compare(boundKeys("chat-1").keys, "F7", "an own command's saved keys")
            compare(boundKeys("hideout").keys, "F5")
            edits.stage("chat-1", 0x1000035, "F8", "")
            edits.stage("settings", 0x4000049, "Ctrl+I", "")
            waitForRendering(page)
            compare(boundKeys("chat-1").keys, "F8")
            compare(boundKeys("settings").keys, "Ctrl+I")
            compare(boundKeys("hideout").keys, "F5", "the others keep theirs")
        }

        function test_an_error_shows() {
            page.error = "Ctrl+D is taken by Spectacle"
            waitForRendering(page)
            verify(visibleTexts().includes("Ctrl+D is taken by Spectacle"))
            page.error = ""
            ShortcutRows.error = "The portal isn't running"
            waitForRendering(page)
            verify(visibleTexts().includes("The portal isn't running"), "the list's own error")
        }
    }
}

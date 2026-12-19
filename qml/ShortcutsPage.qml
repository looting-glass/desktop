import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "json.js" as Json
import "textScale.js" as TextScale

// Settings → Shortcuts, in two parts. General: the window a click on the tray icon opens. Keyboard
// shortcuts: what the desktop is missing for Looting Glass, how its shortcuts are set here, then
// the shortcuts in sections that fold away, with the player's own chat commands under Chat
// commands. Key changes go into `edits`; the own commands are edited in `commands`, and Settings
// saves both. The tray click stays here until Settings saves it: load() takes the config, store()
// writes it into it.
ColumnLayout {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Shortcuts"
    readonly property url navIcon: "image://bundled/qml/icons/nav-shortcuts.svg"
    // The window's AppTheme, for the faded and signal colours and the icon set.
    required property var appTheme
    required property ShortcutEdits edits
    // The shortcuts, a list model with the roles id, section, description, line (a built-in chat
    // command's), onlyIn ("PoE 1", or empty), inGame, keys and own (one of the player's chat
    // commands, edited in `commands` instead), and the properties gameOnly, bindHelp and file (as
    // JSON; file empty for none) and error: `ShortcutRows` (src/shortcut_rows_model.rs).
    required property var shortcuts
    // The player's own chat commands being edited, a list model with the roles id (empty until
    // Save gives a new one its id), line and keys, and add(), remove(index) and
    // setLine(index, line): `ChatCommands` (src/chat_commands_model.rs).
    required property var commands
    // `platform::DesktopInfo`: { missing: [...], summary }, or null.
    property var desktop: null
    // Why the last change to the shortcuts failed, or empty.
    property string error
    // Hyprland: keep the binds in the file at `path`.
    signal useFile(string path)
    // Open the desktop's own shortcut editor.
    signal changeShortcutsClicked()
    spacing: 4

    // Game shortcuts take their keys only while the game is in front (KDE, Windows).
    readonly property bool gameOnly: shortcuts.gameOnly
    readonly property var bindHelp: Json.parse(shortcuts.bindHelp, { text: "", snippet: "", desktop_editor: false }, "bind help")
    // The sections (`shortcut_list::Section`), and the ones folded away.
    readonly property var sections: [["price-check", "Price check"], ["windows", "Windows"], ["chat-commands", "Chat commands"]]
    property var folded: ({})

    function load(cfg) {
        trayClick.currentIndex = Math.max(0, trayClick.indexOfValue(cfg.tray.click))
    }

    function store(cfg) {
        cfg.tray.click = trayClick.currentValue
    }

    function toggleSection(key) {
        const f = Object.assign({}, folded)
        f[key] = !f[key]
        folded = f
    }

    PartHeading { text: "General" }
    RowLayout {
        spacing: 12
        Label { text: "Clicking the tray icon opens:" }
        ComboBox {
            id: trayClick
            objectName: "trayClick"
            // `TrayClick`'s names, which are the shortcuts' that open the same windows.
            model: [
                { value: "currency", text: "Currency" },
                { value: "manual-check", text: "Manual check" },
                { value: "settings", text: "Settings" },
            ]
            textRole: "text"
            valueRole: "value"
        }
    }
    PartHeading { text: "Keyboard shortcuts"; Layout.topMargin: 16 }
    Repeater {
        model: page.desktop ? page.desktop.missing : []
        Label {
            required property string modelData
            text: modelData
            color: page.appTheme.caution
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.bottomMargin: 6
        }
    }

    // Hyprland: the file Looting Glass binds the keys in.
    Loader {
        id: fileBox
        active: page.shortcuts.file !== ""
        visible: active
        Layout.fillWidth: true
        Layout.bottomMargin: 6
        sourceComponent: ShortcutFileBox {
            width: fileBox.width
            appTheme: page.appTheme
            file: Json.parse(page.shortcuts.file, null, "shortcut file")
            onUseFile: path => page.useFile(path)
        }
    }
    Label {
        text: page.bindHelp.text
        wrapMode: Text.Wrap
        color: page.appTheme.secondaryText
        Layout.fillWidth: true
        Layout.bottomMargin: 6
    }
    // The shortcuts in sections. Where they're lines in the window manager's config instead
    // (Sway, Umbriel), those lines are shown below.
    ScrollView {
        visible: page.bindHelp.snippet === ""
        Layout.fillWidth: true
        Layout.fillHeight: true
        contentWidth: availableWidth
        ColumnLayout {
            width: parent.width
            spacing: 4
            Repeater {
                model: page.sections
                ColumnLayout {
                    id: section
                    required property var modelData
                    required property int index
                    readonly property string key: modelData[0]
                    readonly property bool folded: page.folded[key] === true
                    readonly property bool chat: key === "chat-commands"
                    Layout.fillWidth: true
                    spacing: 4
                    SectionHeader {
                        appTheme: page.appTheme
                        title: section.modelData[1]
                        folded: section.folded
                        onToggled: page.toggleSection(section.key)
                        Layout.fillWidth: true
                        Layout.topMargin: section.index === 0 ? 0 : 8
                    }
                    // Every section runs over all the shortcuts and shows its own: Qt Quick's
                    // SortFilterProxyModel would filter them, but needs Qt 6.10, and Windows builds
                    // with 6.8. The list is a few dozen rows.
                    Repeater {
                        model: page.shortcuts
                        RowLayout {
                            id: entry
                            required property var model
                            visible: !section.folded && model.section === section.key && !model.own
                            Layout.fillWidth: true
                            spacing: 8
                            Label { text: entry.model.description; elide: Text.ElideRight }
                            // A chat command's line, or the one game that has it.
                            Label {
                                visible: text !== "" && entry.model.onlyIn === ""
                                text: entry.model.line
                                font.family: "monospace"
                                color: page.appTheme.secondaryText
                            }
                            Tag {
                                visible: text !== ""
                                text: entry.model.onlyIn
                                tint: page.appTheme.caution
                            }
                            InGameTag { visible: page.gameOnly && entry.model.inGame }
                            Item { Layout.fillWidth: true }
                            BoundKeys {
                                appTheme: page.appTheme
                                edits: page.edits
                                shortcutId: entry.model.id
                                savedKeys: entry.model.keys
                            }
                        }
                    }
                    // Edited in place, so typing in a line, or adding or deleting another command,
                    // keeps the line's field and its focus.
                    Repeater {
                        model: section.chat ? page.commands : null
                        RowLayout {
                            id: own
                            required property var model
                            required property int index
                            visible: !section.folded
                            Layout.fillWidth: true
                            spacing: 8
                            TextField {
                                objectName: "commandLine"
                                text: own.model.line
                                placeholderText: "/afk back in 5"
                                font.family: "monospace"
                                onTextEdited: page.commands.setLine(own.index, text)
                                Layout.fillWidth: true
                            }
                            InGameTag { visible: page.gameOnly }
                            BoundKeys {
                                visible: own.model.id !== ""
                                appTheme: page.appTheme
                                edits: page.edits
                                shortcutId: own.model.id
                                savedKeys: own.model.keys
                                action: deleteOwn
                            }
                            Label {
                                visible: own.model.id === ""
                                text: "Save, then set its keys"
                                color: page.appTheme.faintText
                            }
                            Loader { active: own.model.id === ""; visible: active; sourceComponent: deleteOwn }
                            Component {
                                id: deleteOwn
                                ToolButton {
                                    objectName: "deleteCommand"
                                    icon.name: page.appTheme.desktopIcons ? "edit-delete" : ""
                                    icon.source: page.appTheme.iconSource("qml/icons/delete.svg")
                                    ToolTip.visible: hovered
                                    ToolTip.text: "Delete this command"
                                    onClicked: page.commands.remove(own.index)
                                }
                            }
                        }
                    }
                    Button {
                        objectName: "addCommand"
                        visible: section.chat && !section.folded
                        text: "Add your own command"
                        icon.name: page.appTheme.desktopIcons ? "list-add" : ""
                        icon.source: page.appTheme.iconSource("qml/icons/add.svg")
                        onClicked: page.commands.add()
                    }
                }
            }
        }
    }
    ColumnLayout {
        spacing: 4
        Layout.fillWidth: true
        TextArea {
            visible: text !== ""
            readOnly: true
            selectByMouse: true
            font.family: "monospace"
            wrapMode: TextEdit.NoWrap
            Layout.fillWidth: true
            text: page.bindHelp.snippet
        }
        Label {
            visible: text !== ""
            text: page.error || page.shortcuts.error
            color: page.appTheme.danger
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.topMargin: 6
        }
        Button {
            visible: page.bindHelp.desktop_editor
            text: "Change shortcuts…"
            icon.name: page.appTheme.desktopIcons ? "input-keyboard" : ""
            icon.source: page.appTheme.iconSource("qml/icons/keyboard.svg")
            onClicked: page.changeShortcutsClicked()
            Layout.topMargin: 6
        }
    }
    Label {
        visible: text !== ""
        text: page.desktop ? page.desktop.summary : ""
        color: page.appTheme.secondaryText
        font.pointSize: TextScale.points(8)
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }

    // Heads General and Keyboard shortcuts: larger than the sections' headers and without their
    // fold, so the tray click doesn't read as a fourth section of keys. The part below General
    // keeps twice the sections' 8 pixels above it, so the two parts stand apart.
    component PartHeading: Label {
        font.pointSize: TextScale.points(11)
        font.bold: true
        Layout.bottomMargin: 4
    }

    // Marks a shortcut that works only while the game is in front.
    component InGameTag: Tag {
        text: "In game"
        tint: page.appTheme.secondaryText
        ToolTip.visible: hovered
        ToolTip.text: "Works only while Path of Exile is in front. Elsewhere its keys stay the other programs'."
    }
}

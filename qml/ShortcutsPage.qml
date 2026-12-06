import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// Settings → Shortcuts: what the desktop is missing for Looting Glass, how its shortcuts are set
// here, then the shortcuts in sections that fold away, with the player's own chat commands under
// Chat commands. Key changes go into `edits`; the own commands are edited here, and Settings
// saves both.
ColumnLayout {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Shortcuts"
    readonly property string navIcon: "nav-shortcuts"
    // The window's AppTheme, for the faded and signal colours and the icon set.
    required property var appTheme
    required property ShortcutEdits edits
    // `platform::ShortcutList`, or null while it loads.
    property var shortcutList: null
    // `platform::DesktopInfo`: { missing: [...], summary }, or null.
    property var desktop: null
    // Why the last change to the shortcuts failed, or empty.
    property string error
    // The player's own chat commands ({ id, line }); a new one has no id until it's saved
    // (`ChatConfig::assign_ids`).
    property var commands: []
    // Hyprland: keep the binds in the file at `path`.
    signal useFile(string path)
    // Open the desktop's own shortcut editor.
    signal changeShortcutsClicked()
    spacing: 4

    readonly property var rows: shortcutList ? shortcutList.rows : []
    // Game shortcuts take their keys only while the game is in front (KDE, Windows).
    readonly property bool gameOnly: shortcutList ? shortcutList.game_only : false
    readonly property var bindHelp: shortcutList ? shortcutList.bind_help : ({ text: "", snippet: "", desktop_editor: false })
    // The sections (`shortcut_list::Section`), and the ones folded away.
    readonly property var sections: [["price-check", "Price check"], ["windows", "Windows"], ["chat-commands", "Chat commands"]]
    property var folded: ({})

    function toggleSection(key) {
        const f = Object.assign({}, folded)
        f[key] = !f[key]
        folded = f
    }

    function addCommand() { commands = commands.concat([{ id: "", line: "" }]) }
    function removeCommand(index) { commands = commands.filter((c, i) => i !== index) }
    // In place, without a new list: the field being typed in would be made again, and lose the
    // keyboard focus.
    function setCommandLine(index, line) { commands[index].line = line }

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
        active: page.shortcutList !== null && page.shortcutList.file !== null
        visible: active
        Layout.fillWidth: true
        Layout.bottomMargin: 6
        sourceComponent: ShortcutFileBox {
            width: fileBox.width
            appTheme: page.appTheme
            file: page.shortcutList.file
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
                    Repeater {
                        model: section.folded ? [] : page.rows.filter(r => r.section === section.key && !r.own)
                        RowLayout {
                            id: entry
                            required property var modelData
                            Layout.fillWidth: true
                            spacing: 8
                            Label { text: entry.modelData.description; elide: Text.ElideRight }
                            // A chat command's line, or the one game that has it.
                            Label {
                                visible: text !== "" && entry.modelData.only_in === ""
                                text: entry.modelData.line
                                font.family: "monospace"
                                color: page.appTheme.secondaryText
                            }
                            Tag {
                                visible: text !== ""
                                text: entry.modelData.only_in
                                tint: page.appTheme.caution
                            }
                            InGameTag { visible: page.gameOnly && entry.modelData.in_game }
                            Item { Layout.fillWidth: true }
                            BoundKeys {
                                appTheme: page.appTheme
                                edits: page.edits
                                shortcutId: entry.modelData.id
                                savedKeys: entry.modelData.keys
                            }
                        }
                    }
                    Repeater {
                        model: section.folded || !section.chat ? [] : page.commands
                        RowLayout {
                            id: own
                            required property var modelData
                            required property int index
                            readonly property var row: page.rows.find(r => r.id === modelData.id)
                            Layout.fillWidth: true
                            spacing: 8
                            TextField {
                                objectName: "commandLine"
                                text: own.modelData.line
                                placeholderText: "/afk back in 5"
                                font.family: "monospace"
                                onTextEdited: page.setCommandLine(own.index, text)
                                Layout.fillWidth: true
                            }
                            InGameTag { visible: page.gameOnly }
                            BoundKeys {
                                visible: own.modelData.id !== ""
                                appTheme: page.appTheme
                                edits: page.edits
                                shortcutId: own.modelData.id
                                savedKeys: own.row ? own.row.keys : ""
                                action: deleteOwn
                            }
                            Label {
                                visible: own.modelData.id === ""
                                text: "Save, then set its keys"
                                color: page.appTheme.faintText
                            }
                            Loader { active: own.modelData.id === ""; visible: active; sourceComponent: deleteOwn }
                            Component {
                                id: deleteOwn
                                ToolButton {
                                    objectName: "deleteCommand"
                                    icon.name: page.appTheme.desktopIcons ? "edit-delete" : ""
                                    icon.source: "qrc:/lootingglass/icons/delete.svg"
                                    ToolTip.visible: hovered
                                    ToolTip.text: "Delete this command"
                                    onClicked: page.removeCommand(own.index)
                                }
                            }
                        }
                    }
                    Button {
                        objectName: "addCommand"
                        visible: section.chat && !section.folded
                        text: "Add your own command"
                        icon.name: page.appTheme.desktopIcons ? "list-add" : ""
                        icon.source: "qrc:/lootingglass/icons/add.svg"
                        onClicked: page.addCommand()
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
            text: page.error || (page.shortcutList ? page.shortcutList.error : "")
            color: page.appTheme.danger
            wrapMode: Text.Wrap
            Layout.fillWidth: true
            Layout.topMargin: 6
        }
        Button {
            visible: page.bindHelp.desktop_editor
            text: "Change shortcuts…"
            icon.name: page.appTheme.desktopIcons ? "input-keyboard" : ""
            icon.source: "qrc:/lootingglass/icons/keyboard.svg"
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

    // Marks a shortcut that works only while the game is in front.
    component InGameTag: Tag {
        text: "In game"
        tint: page.appTheme.secondaryText
        ToolTip.visible: hovered
        ToolTip.text: "Works only while Path of Exile is in front. Elsewhere its keys stay the other programs'."
    }
}

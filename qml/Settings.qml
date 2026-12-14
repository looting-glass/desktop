import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// Settings window: category sidebar (like KDE System Settings) + one short form per page.
AppWindow {
    id: win
    title: "Looting Glass Settings"
    sizeAtTen: Qt.size(760, 500)
    minimumSizeAtTen: Qt.size(620, 420)
    // What the sidebar, the widest and tallest page and the footer need at the least. Not their
    // implicit size, which counts a wrapping label as one long line.
    contentMinimumSize: Qt.size(body.Layout.minimumWidth, body.Layout.minimumHeight)
    visible: false

    property var cfg: ({})
    AppTheme { id: theme; target: win.palette }

    FirstFrameMark { window: win; mark: "settings" }
    DevRun { id: devRun }
    // Only present in the config on platforms where Looting Glass registers hotkeys itself (Windows).
    readonly property bool ownShortcuts: cfg.shortcuts !== undefined
    // The saved config (`Config` as JSON), or the one loaded last should it be unreadable.
    function savedConfig() { return Json.parse(Backend.configJson(), cfg, "config") }

    // Shortcut keys changed on the Shortcuts page, until Save; Close discards the recorded ones.
    ShortcutEdits {
        id: shortcutEdits
        // "type" where Looting Glass registers the keys itself (Windows), "record" where it edits
        // the desktop's (KDE) or writes them for it (Hyprland), "show" where the desktop's editor
        // or config does.
        mode: win.ownShortcuts ? "type" : ShortcutRows.editableHere ? "record" : "show"
        onCheckRequested: (id, key) => Backend.checkShortcut(id, key)
        onRecordingToggled: on => {
            if (on) Backend.shortcutError = ""
            Backend.blockShortcuts(on)
        }
    }

    function load() {
        cfg = savedConfig()
        gamePage.load(cfg)
        mapsPage.load(cfg)
        tradePage.load(cfg)
        appearancePage.load(cfg.appearance)
        aboutPage.load(cfg)
        shortcutEdits.discardTyped()
        ChatCommands.load()
        saveStatus.text = ""
        Backend.refreshLeagues()
        Backend.refreshShortcuts()
    }

    Connections {
        target: Backend
        function onGameLabelChanged() {
            if (win.visible)
                gamePage.followGame(savedConfig().game === "poe2")
        }
        function onShortcutCheckChanged() {
            const c = Json.parse(Backend.shortcutCheck, null, "shortcut check")
            if (c === null)
                return
            if (c.refused !== "")
                Backend.shortcutError = c.refused
            else
                shortcutEdits.stage(c.id, c.key, c.keys, c.conflict)
        }
        // The search Copy stash search asked for.
        function onStashSearchReady(json) {
            const search = Json.parse(json, null, "stash search")
            if (search !== null)
                mapsPage.showStashSearch(search)
        }
    }

    function save() {
        // An unreadable theme code would be saved and then quietly shown as Looting Glass.
        if (appearancePage.error !== "") {
            nav.currentIndex = listedPages.indexOf(appearancePage)
            saveStatus.text = "Not saved: the theme code isn't valid."
            return false
        }
        const c = cfg
        gamePage.store(c)
        mapsPage.store(c)
        tradePage.store(c)
        c.appearance = appearancePage.appearance()
        aboutPage.store(c)
        // If they can't be read, the commands loaded are saved: an empty list would delete them.
        c.chat.commands = Json.parse(ChatCommands.commands(), c.chat.commands, "chat commands")
        for (const id in shortcutEdits.typed)
            c.shortcuts[id] = shortcutEdits.typed[id].trim()
        const err = Backend.saveConfig(JSON.stringify(c))
        if (err === "") {
            // Kept when the save fails, so typed keys aren't lost to an error.
            shortcutEdits.discardTyped()
            // A chat command added here got its id when saved (`ChatConfig::assign_ids`).
            cfg.chat = savedConfig().chat
            ChatCommands.load()
        }
        // After the config, so a chat command added here is known by its id.
        const keys = shortcutEdits.recordedKeys()
        if (Object.keys(keys).length > 0)
            Backend.bindShortcuts(JSON.stringify(keys))
        shortcutEdits.discardRecorded()
        saveStatus.text = err === "" ? "Saved." : "Error: " + err
        return err === ""
    }

    onVisibleChanged: {
        if (reopening) return
        if (visible) {
            Backend.shortcutError = ""
            load()
        } else {
            Backend.blockShortcuts(false)
            shortcutEdits.discardRecorded()
        }
    }

    function showAbout() {
        nav.currentIndex = listedPages.indexOf(aboutPage)
        bringToFront()
    }

    // Wayland doesn't let an app raise its own window from the tray, so an open window behind
    // others is closed and shown again, keeping unsaved edits (no reload, nothing discarded).
    property bool reopening: false
    function bringToFront() {
        if (visible) {
            reopening = true
            hide()
            show()
            reopening = false
        } else {
            show()
        }
        raise()
        requestActivate()
    }

    // The window's content, which is what's pictured (Snapshotter).
    readonly property Item content: page

    // Shows the page called `name` ("Game", "Trade", …).
    function showPage(name) {
        nav.currentIndex = listedPages.findIndex(p => p.title === name)
    }
    // Shows `appearance` on the Appearance page in place of the saved one, or the saved one again
    // for null. It's saved only if Save is pressed.
    function previewAppearance(appearance) {
        appearancePage.load(appearance || cfg.appearance)
    }

    // The pages in the sidebar, in their order on the stack, less any not `listed` now.
    readonly property var listedPages: {
        const listed = []
        for (const p of pages.children)
            if (p.listed !== false) listed.push(p)
        return listed
    }

    Rectangle {
        id: page
        anchors.fill: parent
        color: win.palette.window

        ColumnLayout {
            id: body
            anchors.fill: parent
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                // ── Sidebar ──────────────────────────────────────────
                Rectangle {
                    Layout.fillHeight: true
                    Layout.preferredWidth: TextScale.pixels(180)
                    color: win.palette.base

                    ListView {
                        id: nav
                        anchors.fill: parent
                        anchors.margins: 4
                        // Items start further right; their highlight reaches back (leftInset) so the
                        // accent bar has room before the icon. Breeze ignores leftPadding here.
                        anchors.leftMargin: 12
                        model: win.listedPages
                        currentIndex: 0
                        spacing: 2
                        delegate: ItemDelegate {
                            id: navItem
                            required property var modelData
                            required property int index
                            width: ListView.view.width
                            text: modelData.title
                            // Bundled monochrome icons, tinted with the text colour. Drawn here rather
                            // than via icon.source: Breeze doesn't recolour bundled icons.
                            contentItem: RowLayout {
                                spacing: 8
                                IconImage {
                                    source: navItem.modelData.navIcon
                                    color: win.palette.windowText
                                    sourceSize: Qt.size(16, 16)
                                    Layout.preferredWidth: 16
                                    Layout.preferredHeight: 16
                                }
                                Label { text: navItem.text; Layout.fillWidth: true }
                            }
                            // Same selected look as checked filter rows in the overlay.
                            leftInset: -8
                            background: AccentTint {
                                accent: win.palette.highlight
                                bar: theme.selectionBar
                                active: navItem.ListView.isCurrentItem
                                hovered: navItem.hovered
                            }
                            onClicked: nav.currentIndex = index
                        }
                    }
                }
                Rectangle { Layout.fillHeight: true; implicitWidth: 1; color: win.palette.mid; opacity: 0.5 }

                // ── Pages ────────────────────────────────────────────
                StackLayout {
                    id: pages
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: 8
                    // Room between the widest page and the window's edge.
                    Layout.rightMargin: 16
                    currentIndex: {
                        const shown = win.listedPages[nav.currentIndex]
                        for (let i = 0; i < children.length; i++)
                            if (children[i] === shown) return i
                        return -1
                    }

                    GamePage {
                        id: gamePage
                        leagues: Json.parse(Backend.leagues, {}, "leagues")
                    }
                    TradePage { id: tradePage }
                    AppearancePage {
                        id: appearancePage
                        appTheme: theme
                        onSaveAndRestart: if (win.save()) restartError = Backend.relaunch()
                    }
                    ShortcutsPage {
                        id: shortcutsPage
                        appTheme: theme
                        edits: shortcutEdits
                        shortcuts: ShortcutRows
                        commands: ChatCommands
                        desktop: Json.parse(Backend.desktopInfo, null, "desktop")
                        error: Backend.shortcutError
                        onUseFile: path => Backend.useShortcutFile(path)
                        onChangeShortcutsClicked: Backend.configureShortcuts()
                    }
                    MapsPage {
                        id: mapsPage
                        appTheme: theme
                        poe2: gamePage.poe2
                        listed: gamePage.mapCheck
                        onCopyStashSearch: (game, deadly) => Backend.copyStashSearch(game, JSON.stringify(deadly))
                    }
                    AboutPage {
                        id: aboutPage
                        appTheme: theme
                        version: Backend.version
                        updateVersion: Backend.updateVersion
                        updateNotes: Backend.updateNotes
                        updateUrl: Backend.updateUrl
                        updateMode: Backend.updateMode
                        updateBusy: Backend.updateBusy
                        updateReady: Backend.updateReady
                        updateStatus: Backend.updateStatus
                        lastChecked: Backend.lastChecked
                        configPath: devRun.hidesPrivate ? "" : Backend.configPath()
                        logFolderUrl: devRun.hidesPrivate ? "" : Backend.logFolderUrl()
                        onInstallClicked: Backend.installUpdate()
                        onRestartClicked: Backend.restartApp()
                        onCheckClicked: Backend.checkUpdates()
                    }
                }
            }

            // ── Footer ───────────────────────────────────────────────
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: win.palette.mid; opacity: 0.5 }
            RowLayout {
                Layout.fillWidth: true
                Layout.margins: 8
                Label { id: saveStatus; color: theme.secondaryText; Layout.fillWidth: true }
                Button {
                    objectName: "saveButton"
                    text: "Save"
                    icon.name: theme.desktopIcons ? "document-save" : ""
                    icon.source: theme.iconSource("qml/icons/save.svg")
                    highlighted: true
                    onClicked: win.save()
                }
                Button {
                    text: "Close"
                    icon.name: theme.desktopIcons ? "dialog-close" : ""
                    icon.source: theme.iconSource("qml/icons/close.svg")
                    onClicked: win.close()
                }
            }
        }
    }
}

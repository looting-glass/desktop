import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json

// Settings window: category sidebar (like KDE System Settings) + one short form per page.
ApplicationWindow {
    id: win
    title: "Looting Glass Settings"
    width: 760
    height: 500
    minimumWidth: 620
    minimumHeight: 420
    visible: false

    property var cfg: ({})
    AppTheme { id: theme; target: win.palette }

    FirstFrameMark { window: win; mark: "settings" }
    // Only present in the config on platforms where Looting Glass registers hotkeys itself (Windows).
    readonly property bool ownShortcuts: cfg.shortcuts !== undefined
    readonly property var shortcutList: Json.parse(Backend.shortcuts, null, "shortcuts")
    // The saved config (`Config` as JSON), or the one loaded last should it be unreadable.
    function savedConfig() { return Json.parse(Backend.configJson(), cfg, "config") }

    // Shortcut keys changed on the Shortcuts page, until Save; Close discards the recorded ones.
    ShortcutEdits {
        id: shortcutEdits
        // "type" where Looting Glass registers the keys itself (Windows), "record" where it edits
        // the desktop's (KDE) or writes them for it (Hyprland), "show" where the desktop's editor
        // or config does.
        mode: win.ownShortcuts ? "type" : win.shortcutList && win.shortcutList.editable_here ? "record" : "show"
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
        shortcutsPage.commands = cfg.chat.commands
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
            nav.currentIndex = visibleCategories.findIndex(cat => cat.name === "Appearance")
            saveStatus.text = "Not saved: the theme code isn't valid."
            return false
        }
        const c = cfg
        gamePage.store(c)
        mapsPage.store(c)
        tradePage.store(c)
        c.appearance = appearancePage.appearance()
        aboutPage.store(c)
        c.chat.commands = shortcutsPage.commands
        for (const id in shortcutEdits.typed)
            c.shortcuts[id] = shortcutEdits.typed[id].trim()
        const err = Backend.saveConfig(JSON.stringify(c))
        if (err === "") {
            // Kept when the save fails, so typed keys aren't lost to an error.
            shortcutEdits.discardTyped()
            // A chat command added here got its id when saved (`ChatConfig::assign_ids`).
            cfg.chat = savedConfig().chat
            shortcutsPage.commands = cfg.chat.commands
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
        nav.currentIndex = visibleCategories.length - 1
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

    // Page background as a real item so it can be captured (LOOTINGGLASS_SNAPSHOT):
    // saves each of `shots` as its `file` in `dir`.
    function snapshot(dir) {
        win.width = 760
        win.height = 440
        snapTimer.dir = dir
        snapTimer.step = 0
        snapTimer.showShot(snapTimer.shots[0])
        snapTimer.start()
    }
    Timer {
        id: snapTimer
        property string dir
        property int step: 0
        // `page` is a category name; `appearance`, if set, is shown on the Appearance page instead
        // of the saved one; `height`, if set, replaces the usual 440 pixels.
        readonly property var shots: [
            { file: "settings-game.png", page: "Game" },
            { file: "settings-trade.png", page: "Trade" },
            { file: "settings-appearance.png", page: "Appearance" },
            // Colours unlike the built-in themes', to show a theme of your own.
            { file: "settings-custom-theme.png", page: "Appearance",
              appearance: { theme: "custom", mode: "system", colors: "lg1:1f1a17,e8833a,3fb5a8" } },
            // Tall enough for all three sections and a chat command of your own.
            { file: "settings-shortcuts.png", page: "Shortcuts", height: 760 },
            { file: "settings-about.png", page: "About" }]
        function showShot(shot) {
            win.height = shot.height || 440
            nav.currentIndex = win.visibleCategories.findIndex(c => c.name === shot.page)
            appearancePage.load(shot.appearance || win.cfg.appearance)
        }
        interval: 800
        onTriggered: page.grabToImage(r => {
            r.saveToFile(dir + "/" + shots[step].file)
            if (step + 1 < shots.length) {
                step++
                showShot(shots[step])
                start()
            } else {
                appearancePage.load(win.cfg.appearance)
                console.warn("snapshot: settings saved")
            }
        })
    }

    readonly property var categories: [
        { name: "Game", icon: "nav-game" },
        { name: "Trade", icon: "nav-trade" },
        { name: "Appearance", icon: "nav-appearance" },
        { name: "Shortcuts", icon: "nav-shortcuts" },
        { name: "Maps", icon: "nav-maps" },
        { name: "About", icon: "nav-about" },
    ]
    // The Maps page shows while the map check is on.
    readonly property var visibleCategories: categories.filter(c => c.name !== "Maps" || gamePage.mapCheck)

    Rectangle {
        id: page
        anchors.fill: parent
        color: win.palette.window

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                // ── Sidebar ──────────────────────────────────────────
                Rectangle {
                    Layout.fillHeight: true
                    Layout.preferredWidth: 180
                    color: win.palette.base

                    ListView {
                        id: nav
                        anchors.fill: parent
                        anchors.margins: 4
                        // Items start further right; their highlight reaches back (leftInset) so the
                        // accent bar has room before the icon. Breeze ignores leftPadding here.
                        anchors.leftMargin: 12
                        model: win.visibleCategories
                        currentIndex: 0
                        spacing: 2
                        delegate: ItemDelegate {
                            id: navItem
                            required property var modelData
                            required property int index
                            width: ListView.view.width
                            text: modelData.name
                            // Bundled monochrome icons, tinted with the text colour. Drawn here rather
                            // than via icon.source: Breeze doesn't recolour bundled icons.
                            contentItem: RowLayout {
                                spacing: 8
                                IconImage {
                                    source: "qrc:/lootingglass/icons/" + navItem.modelData.icon + ".svg"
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
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: 8
                    currentIndex: win.categories.findIndex(c => c.name === (win.visibleCategories[nav.currentIndex] || {}).name)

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
                        shortcutList: win.shortcutList
                        desktop: Json.parse(Backend.desktopInfo, null, "desktop")
                        error: Backend.shortcutError
                        onUseFile: path => Backend.useShortcutFile(path)
                        onChangeShortcutsClicked: Backend.configureShortcuts()
                    }
                    MapsPage {
                        id: mapsPage
                        appTheme: theme
                        poe2: gamePage.poe2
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
                        // Not in snapshots, where it would show the path on this machine.
                        configPath: Backend.snapshotDir === "" ? Backend.configPath() : ""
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
                    text: "Save"
                    icon.name: theme.desktopIcons ? "document-save" : ""
                    icon.source: "qrc:/lootingglass/icons/save.svg"
                    highlighted: true
                    onClicked: win.save()
                }
                Button {
                    text: "Close"
                    icon.name: theme.desktopIcons ? "dialog-close" : ""
                    icon.source: "qrc:/lootingglass/icons/close.svg"
                    onClicked: win.close()
                }
            }
        }
    }
}

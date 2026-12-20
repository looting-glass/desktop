pragma Singleton
import QtQuick

// Stands in for the Rust Backend (src/bridge.rs) in the QML tests, so components and whole windows
// can load without the app: the same properties, calls and signals, with values from a quiet
// session (no item checked yet, default config). Calls the tests look at are recorded; a test sets
// the values it needs.
QtObject {
    // ── Look ──────────────────────────────────────────────────────────
    property bool breezeStyle: false
    // Settings → Appearance's text size, as a factor of the desktop's font.
    property real textScale: 1
    // AppTheme's colours (`theme::Looks` as JSON), the same in light and dark, with no palette to
    // set.
    readonly property var look: ({ secondaryText: 0.7, faintText: 0.5, danger: "red", caution: "orange", positive: "green" })
    property string themeLooks: JSON.stringify({ light: look, dark: look })

    // ── Dev runs ──────────────────────────────────────────────────────
    property bool measuring: false
    property string snapshotDir: ""
    property string demoText: ""

    // ── The overlay and its price check ───────────────────────────────
    property bool overlayVisible: false
    property bool copying: false
    property string overlayState: ""
    property int rateWait: 0
    property string rateWarning: ""
    property string title: ""
    property string message: ""
    property int check: 0
    property string spec: ""
    property bool edited: false
    property string ninja: ""
    property string ninjaDetail: ""
    property string exchange: ""
    property string mapInfo: ""
    // The listing open in the item pane (-1 for none), and its item as JSON.
    property int openListing: -1
    property string itemPane: ""
    property string tradeUrl: ""
    property string suggestion: ""
    property string infoUrl: ""
    property string infoLabel: "poedb"
    property string gameLabel: "PoE 1 · Standard"
    // Where the overlay is, as config.toml's [overlay] says by default.
    property string overlayScreen: ""
    property int side: 0
    property int overlayWidth: 380
    property int overlayMaxHeight: 0
    property int marginTop: 80
    property int marginSide: 24
    property bool pinned: false

    // ── Settings ──────────────────────────────────────────────────────
    property string desktopInfo: ""
    property string shortcutError: ""
    property string shortcutCheck: ""
    property string leagues: ""
    // `Config` as JSON, with what the Settings pages read.
    property var config: ({
        game: "poe1", contact: "",
        poe1: { league: "Standard", map_check: { deadly: [], annoying: [] } },
        poe2: { league: "Standard", map_check: { deadly: [], annoying: [] } },
        trade: { status: "securable", stat_tolerance: 20, min_from_tier: false, max_results: 20 },
        appearance: { theme: "system", mode: "system", colors: "", text_size: "medium" },
        updates: { check: true }, links: { site: "poedb" }, map_check: { enabled: true },
        chat: { commands: [] }, tray: { click: "currency" },
    })
    // What `themePreview` answers: the built-in themes and a look with its swatches.
    readonly property var previewLook: Object.assign({
        palette: { window: "#202020", windowText: "#eeeeee", highlight: "#3daee9", mid: "#444444" },
        swatches: { background: "#202020", accent: "#3daee9", selectionBar: "#3daee9" },
        selectionBar: "#3daee9",
    }, look)

    // ── About ─────────────────────────────────────────────────────────
    property string version: "0.12.0"
    property string updateVersion: ""
    property string updateUrl: ""
    property string updateNotes: ""
    property string updateMode: "install"
    property string updateStatus: ""
    property bool updateBusy: false
    property bool updateReady: false
    property string lastChecked: ""

    // ── What the tests look at ────────────────────────────────────────
    // The manual check's answer: why the text can't be checked, or empty when it went out.
    property string checkError: ""
    // The texts the manual check sent, and the windows opened.
    property var checkedTexts: []
    property int settingsOpened: 0
    // The places (with the width the overlay is shown at) and saves the overlay's drags asked for.
    property var placed: []
    property int overlaySaves: 0
    // Configs saved from Settings, as JSON.
    property var savedConfigs: []
    // The overlay's edits to its spec, each as [invokable, arguments…], and its searches.
    property var specEdits: []
    property int searches: 0
    // The listings clicked, by row, and how often the item pane was closed.
    property var listingClicks: []
    property int listingCloses: 0

    signal openManual()
    signal openCurrency()
    signal openSettings()
    signal openAbout()
    signal openUrl(string url)
    signal stashSearchReady(string search)

    function checkText(text) {
        checkedTexts = checkedTexts.concat([text])
        return checkError
    }
    function openSettingsWindow() { settingsOpened++ }
    function placeOverlay(corner, width, monitorSize) { placed = placed.concat([{ corner: corner, width: width }]) }
    function saveOverlay() { overlaySaves++ }
    function hideOverlay() { overlayVisible = false }
    function measureMark(mark) {}
    function search() { searches++ }
    function recordEdit(edit) { specEdits = specEdits.concat([edit]) }
    function toggleFilter(index) { recordEdit(["toggleFilter", index]) }
    function setBound(index, bound, value) { recordEdit(["setBound", index, bound, value]) }
    function clearBound(index, bound) { recordEdit(["clearBound", index, bound]) }
    function toggleBase() { recordEdit(["toggleBase"]) }
    function toggleWidened() { recordEdit(["toggleWidened"]) }
    // As `trade::widened_tolerance`.
    function widenedTolerance(tolerance) { return tolerance * 2 }
    function stepCorruptedSearch() { recordEdit(["stepCorruptedSearch"]) }
    function chooseRarity(rarity) { recordEdit(["chooseRarity", rarity]) }
    function toggleSellers() { recordEdit(["toggleSellers"]) }
    function clickListing(row) { listingClicks = listingClicks.concat([row]) }
    function closeListing() { listingCloses++ }
    // As `placement::with_pane_left_edge`: moved left only as far as the pane needs.
    function withPaneLeftEdge(x, width, pane, monitor) {
        return Math.max(0, Math.min(x, monitor.width - width - pane))
    }
    function markMapMod(template, level) {}
    function overlayCorner(side, marginSide, marginTop, width, monitor) {
        return Qt.point(side === 1 ? marginSide : monitor.width - width - marginSide, marginTop)
    }
    function overlayHeightLimit(top, monitor) { return Math.max(0, monitor.height - top) }
    function draggedWidth(x, width, dx, monitor, contentWidth) { return Math.max(width + dx, contentWidth) }
    function draggedHeight(y, height, dy, monitor) { return height + dy }

    function configJson() { return JSON.stringify(config) }
    function configPath() { return "~/.config/lootingglass/config.toml" }
    function saveConfig(json) {
        savedConfigs = savedConfigs.concat([json])
        return ""
    }
    // The tiles `theme::choices` lists: System, the presets and Custom, so the page is as tall as
    // in the app.
    readonly property var themeChoices: [["system", "System"], ["looting-glass", "Looting Glass"], ["exile", "Exile"],
                                         ["frost", "Frost"], ["verdant", "Verdant"], ["custom", "Custom"]].map(([id, label]) => ({
        id: id, label: label,
        swatches: id === "system" || id === "custom" ? null : { light: previewLook.swatches, dark: previewLook.swatches },
    }))
    // As `tray_click::choices`.
    function trayClicks() {
        return JSON.stringify([{ id: "currency", label: "Currency" }, { id: "manual-check", label: "Manual check" },
                               { id: "settings", label: "Settings" }])
    }
    function themePreview(appearanceJson) {
        return JSON.stringify({ looks: { light: previewLook, dark: previewLook }, error: null,
                                needsRestart: false, choices: themeChoices })
    }
    function themeCode(background, accent, selectionBar) { return "" }
    function relaunch() { return "" }
    function refreshLeagues() {}
    function refreshShortcuts() {}
    function configureShortcuts() {}
    function bindShortcuts(keys) {}
    function useShortcutFile(path) {}
    function checkShortcut(id, key) {}
    function blockShortcuts(on) {}
    function copyStashSearch(game, deadly) {}
    function checkUpdates() {}
    function installUpdate() {}
    function restartApp() {}
}

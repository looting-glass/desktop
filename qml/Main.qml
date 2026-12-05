// Price-check overlay. Made a layer-shell surface (overlay layer) from cpp/main.cpp.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass

Window {
    id: win
    objectName: "overlay"
    visible: Backend.overlayVisible
    color: "transparent"
    // Read from C++ to place the window: its monitor, and on Windows its size and position.
    readonly property string overlayScreen: Backend.overlayScreen
    readonly property int overlayWidth: Backend.overlayWidth
    // A height set with the bottom resize edge is fixed (content scrolls); otherwise fit the content.
    readonly property int overlayHeight: Math.min(Backend.overlayMaxHeight > 0 && Backend.snapshotDir === "" ? Backend.overlayMaxHeight : card.implicitHeight,
                                                  Backend.overlayHeightLimit(cardY, monitorSize))
    property int marginTop: Backend.marginTop
    property int marginSide: Backend.marginSide
    property int side: Backend.side
    // Set from C++ on Linux, where the window covers its monitor and the card is drawn at
    // `cardRect` (the input region). Elsewhere the window is the card, placed by C++.
    property bool coversMonitor: false
    // The monitor's size. When the window covers it, that's the window's size, which comes with
    // the surface; Qt's Screen can name another monitor until the surface has entered its own.
    readonly property size monitorSize: coversMonitor ? Qt.size(width, height) : Qt.size(Screen.width, Screen.height)
    // Where the overlay is on its monitor (read from C++ on Windows), and where the card is
    // drawn in the window.
    readonly property point cardCorner: Backend.overlayCorner(side, marginSide, marginTop, overlayWidth, monitorSize)
    readonly property int cardX: cardCorner.x
    readonly property int cardY: cardCorner.y
    readonly property rect cardRect: coversMonitor ? Qt.rect(cardX, cardY, overlayWidth, overlayHeight)
                                                   : Qt.rect(0, 0, overlayWidth, overlayHeight)
    OverlayDrag { id: overlayDrag; window: win; handle: header.handle }
    // Resize for a ResizeEdge dragged dx across or dy down since the press. On the right-hand
    // side the free edge is the left one: the margin keeps the right edge in place as the
    // overlay grows.
    function dragWidth(dx) {
        const s = overlayDrag.start
        Backend.overlayWidth = Backend.draggedWidth(s.x, s.width, dx, win.monitorSize)
    }
    function dragHeight(dy) {
        const s = overlayDrag.start
        Backend.overlayMaxHeight = Backend.draggedHeight(s.y, s.height, dy, win.monitorSize)
    }
    // Back to fitting the content's height.
    function fitHeight() {
        Backend.overlayMaxHeight = 0
        Backend.saveOverlay()
    }

    // The search spec the filters edit; searched only when asked (EditableSpec).
    EditableSpec {
        id: editable
        onSearchRequested: (spec) => Backend.search(spec)
    }
    // Read-only, for the many bindings that read the spec; edits go through `editable`.
    readonly property alias spec: editable.spec
    readonly property alias rev: editable.rev
    readonly property alias hasSpec: editable.hasSpec
    // A search can go out: there are filters to search with and none is running.
    readonly property bool canSearch: hasSpec && Backend.overlayState !== "loading"
    // Search was pressed while a search ran: it goes out once that one is done, so the press
    // isn't lost (still one search per press).
    property bool searchWaiting: false
    readonly property var rows: {
        try { return JSON.parse(Backend.listings || "[]") } catch (e) { return [] }
    }
    readonly property var exchange: {
        try { return Backend.exchange ? JSON.parse(Backend.exchange) : null } catch (e) { return null }
    }
    readonly property var mapInfo: {
        try { return Backend.mapInfo ? JSON.parse(Backend.mapInfo) : null } catch (e) { return null }
    }
    readonly property int enabledStats: {
        rev
        return hasSpec ? spec.filters.filter(f => f.enabled).length : 0
    }

    Connections {
        target: Backend
        function onSpecChanged() {
            // A new item: a Search pressed for the previous one's filters no longer applies.
            win.searchWaiting = false
            editable.load(Backend.spec)
        }
        function onOverlayStateChanged() {
            if (Backend.overlayState === "result") editable.listed()
            if (win.searchWaiting && win.canSearch) {
                win.searchWaiting = false
                editable.search()
            }
        }
    }

    // Close when clicking back into the game. KWin may briefly take focus away right after
    // showing (e.g. on the first resize); treat an early focus loss as noise and re-activate.
    property bool wasActive: false
    property double activeSince: 0
    onActiveChanged: {
        if (active) {
            wasActive = true
            activeSince = Date.now()
        } else if (wasActive && visible && !Backend.copying) {
            if (Date.now() - activeSince < 600) requestActivate()
            else if (Backend.snapshotDir === "" && !Backend.measuring && !Backend.pinned) Backend.hideOverlay()
        }
    }
    // While the game copies an item, the keyboard is the game's (cpp/main.cpp reads this); the
    // overlay takes it back afterwards, so Esc and Space work on the new result.
    readonly property bool wantsKeyboard: !Backend.copying
    Connections {
        target: Backend
        function onCopyingChanged() {
            if (Backend.copying || !win.visible) return
            win.requestActivate()
            keyboardBack.restart()
        }
    }
    // Not every desktop lets a window take the keyboard back when it asks (wlroots layer shells
    // may not, nor Windows for a window in the background). Then it's shown again, which does:
    // otherwise Esc wouldn't close it, nor would a click into the game.
    Timer {
        id: keyboardBack
        interval: 200
        onTriggered: if (win.visible && !win.active) {
            Backend.overlayVisible = false
            Backend.overlayVisible = true
        }
    }
    onVisibleChanged: {
        if (!visible) wasActive = false
        if (Backend.measuring) {
            if (visible) { measuredShown = false; measuredResult = false }
            else Backend.measureMark("hidden")
        }
    }

    // LOOTINGGLASS_MEASURE: report the overlay's first frame after it opens and its first frame
    // with the result (`measure.rs`).
    property bool measuredShown: false
    property bool measuredResult: false
    onFrameSwapped: {
        if (!Backend.measuring || !visible) return
        if (!measuredShown) { measuredShown = true; Backend.measureMark("shown") }
        if (!measuredResult && Backend.overlayState === "result") { measuredResult = true; Backend.measureMark("result") }
    }

    // Colours come from the window's palette, the same one its controls inherit, so the card and
    // the controls always agree (SystemPalette can differ from the Quick Controls palette).
    readonly property var pal: win.palette
    AppTheme { id: theme; target: win.palette }
    // Pinned: only Esc (or ✕) closes, so Space and clicking the game leave it open.
    // Not in a measuring run, where a key typed elsewhere would hide the overlay mid-measure.
    Shortcut { enabled: !Backend.measuring; sequences: Backend.pinned ? ["Escape"] : ["Escape", "Space"]; onActivated: Backend.hideOverlay() }

    Rectangle {
        id: card
        x: win.cardRect.x
        y: win.cardRect.y
        width: win.cardRect.width
        height: win.cardRect.height
        implicitHeight: col.implicitHeight + 24
        radius: 8
        color: pal.window
        border.color: pal.mid

        ScrollView {
            anchors { fill: parent; margins: 12 }
            contentWidth: availableWidth

            ColumnLayout {
                id: col
                width: parent.width
                spacing: 6

                OverlayHeader {
                    id: header
                    Layout.fillWidth: true
                    appTheme: theme
                    overlayDrag: overlayDrag
                    corner: win.cardCorner
                    title: win.hasSpec ? (win.spec.class || "Item") : mapView.visible ? mapView.map.class : "Looting Glass"
                    pinned: Backend.pinned
                    onMoved: to => Backend.placeOverlay(to, win.monitorSize)
                    onStepsDone: Backend.saveOverlay()
                    onSettingsClicked: Backend.openSettingsWindow()
                    onPinToggled: pinned => {
                        Backend.pinned = pinned
                        Backend.saveOverlaySize()
                    }
                    onCloseClicked: Backend.hideOverlay()
                }
                Label {
                    visible: Backend.overlayState !== "error"
                    text: Backend.title
                    font.pointSize: 11
                    font.bold: true
                    color: pal.highlight
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
                NinjaPrice {
                    appTheme: theme
                    price: Backend.ninja
                    detail: Backend.ninjaDetail
                    Layout.fillWidth: true
                }
                BulkExchange {
                    appTheme: theme
                    exchange: win.exchange
                    Layout.fillWidth: true
                }

                Flow {
                    visible: win.hasSpec
                    Layout.fillWidth: true
                    spacing: 6
                    Chip { appTheme: theme; text: Backend.gameLabel }
                    Chip { appTheme: theme; visible: win.hasSpec && win.spec.item_level != null; text: "Item Level: " + (win.hasSpec ? win.spec.item_level : "") }
                    Chip {
                        readonly property bool corrupted: win.hasSpec && win.spec.corrupted
                        appTheme: theme
                        warn: corrupted
                        muted: !corrupted
                        text: corrupted ? "Corrupted" : "Not corrupted"
                    }
                    Chip { appTheme: theme; accent: true; text: win.enabledStats + " of " + (win.hasSpec ? win.spec.filters.length : 0) + " filters" }
                }
                Label {
                    visible: Backend.overlayState === "error" || Backend.overlayState === "searchError"
                    text: Backend.message
                    color: theme.danger
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }

                MapCheckView {
                    id: mapView
                    appTheme: theme
                    map: win.mapInfo
                    visible: map !== null && Backend.overlayState !== "error"
                    Layout.fillWidth: true
                    onMarked: (template, level) => Backend.markMapMod(template, level)
                }
                FilterEditor {
                    appTheme: theme
                    editable: editable
                    Layout.fillWidth: true
                    onCorruptedSearchClicked: searched => editable.setCorruptedSearch(Backend.nextCorruptedSearch(searched))
                }
                ResultActions {
                    visible: Backend.overlayState !== "error"
                    Layout.fillWidth: true
                    appTheme: theme
                    status: Backend.copying ? "Copying the item…"
                            : Backend.overlayState === "loading"
                            ? (Backend.rateWait > 0 ? "Rate limit: waiting " + Backend.rateWait + " s…"
                               : win.hasSpec ? "Searching…" : "Preparing…")
                            : editable.changed ? "Filters changed"
                            : (Backend.overlayState === "result" ? Backend.message : "")
                    busy: Backend.copying || Backend.overlayState === "loading"
                    filtersChanged: editable.changed
                    suggestion: Backend.suggestion
                    priceNote: Backend.priceNote
                    infoLabel: Backend.infoLabel
                    infoUrl: Backend.infoUrl
                    tradeUrl: Backend.tradeUrl
                    // A press while a search runs is sent once that one is done.
                    onSearchClicked: {
                        if (win.canSearch) editable.search()
                        else if (win.hasSpec) win.searchWaiting = true
                    }
                }
                ListingsTable {
                    appTheme: theme
                    listings: win.rows
                    searched: Backend.overlayState === "result"
                    // Snapshot mode: other players' account names stay out of the screenshots.
                    blurSellers: Backend.snapshotDir !== ""
                    Layout.fillWidth: true
                }
                OverlayFooter {
                    appTheme: theme
                    rateWarning: Backend.rateWarning
                    version: Backend.version
                    updateVersion: Backend.updateVersion
                    Layout.fillWidth: true
                    Layout.topMargin: 2
                    onUpdateClicked: settings.window().showAbout()
                }
            }
        }
        // Resize handles on the free edges (the other edges sit against the screen).
        ResizeEdge {
            horizontal: true
            overlayDrag: overlayDrag
            accent: pal.highlight
            x: win.side === 1 ? 0 : parent.width - width
            width: 6
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            cursorShape: Qt.SizeHorCursor
            onWidthDragged: dx => win.dragWidth(dx)
        }
        ResizeEdge {
            vertical: true
            overlayDrag: overlayDrag
            accent: pal.highlight
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: 6
            cursorShape: Qt.SizeVerCursor
            onHeightDragged: dy => win.dragHeight(dy)
            onReset: win.fitHeight()
        }
        ResizeEdge {
            horizontal: true
            vertical: true
            overlayDrag: overlayDrag
            accent: pal.highlight
            x: win.side === 1 ? 0 : parent.width - width
            anchors.bottom: parent.bottom
            width: 16
            height: 16
            cursorShape: win.side === 1 ? Qt.SizeBDiagCursor : Qt.SizeFDiagCursor
            onWidthDragged: dx => win.dragWidth(dx)
            onHeightDragged: dy => win.dragHeight(dy)
            onReset: win.fitHeight()
        }
    }

    LazyWindow {
        id: settings
        sourceComponent: Settings { transientParent: null }
    }

    LazyWindow {
        id: manual
        sourceComponent: ManualCheck { transientParent: null }
    }

    LazyWindow {
        id: currency
        sourceComponent: CurrencyWindow { transientParent: null }
    }

    // Dev aid (LOOTINGGLASS_SNAPSHOT): render the overlay, then the settings window, to PNGs with
    // transparency — no desktop behind them.
    Timer {
        id: snapTimer
        interval: 1000
        onTriggered: card.grabToImage(r => {
            r.saveToFile(Backend.snapshotDir + (Backend.mapInfo !== "" ? "/map-check.png" : "/overlay.png"))
            console.warn("snapshot: overlay saved")
            // Palette in use, to diagnose colours on other platforms from the snapshot log.
            console.warn("snapshot: palette", ["window", "windowText", "base", "alternateBase", "text",
                "button", "buttonText", "highlight", "highlightedText", "mid", "light", "dark",
                "midlight", "shadow", "placeholderText"].map(r => r + "=" + pal[r]).join(" "))
            settings.window().show()
            settingsSnap.start()
            manual.window().snapshot(Backend.snapshotDir)
            currency.window().snapshot(Backend.snapshotDir)
        })
    }
    Timer {
        id: settingsSnap
        interval: 2500
        onTriggered: settings.window().snapshot(Backend.snapshotDir)
    }
    Connections {
        target: Backend
        function onOverlayStateChanged() {
            if (Backend.snapshotDir !== "" && Backend.overlayState === "result") snapTimer.restart()
        }
    }

    Connections {
        target: Backend
        function onOpenManual() { manual.open() }
        function onOpenCurrency() { currency.open() }
        function onOpenSettings() { settings.window().bringToFront() }
        function onOpenAbout() { settings.window().showAbout() }
        function onOpenUrl(url) { Qt.openUrlExternally(url) }
    }
}

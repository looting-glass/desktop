// Price-check overlay. cpp/overlay.cpp makes it a layer-shell surface (overlay layer) on Wayland,
// otherwise a tool window.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// An ApplicationWindow for its font, which every control and tooltip on it inherits: a plain
// Window has none, so its tooltips stayed at the desktop's size.
ApplicationWindow {
    id: win
    objectName: "overlay"
    visible: Backend.overlayVisible
    color: "transparent"
    // The desktop's font at the text size chosen in Settings.
    font.pointSize: TextScale.points(10)
    // Read from C++ to place the window: its monitor, and on Windows its size and position.
    readonly property string overlayScreen: Backend.overlayScreen
    // The width it's set to, or what the buttons need where that's more: content wider than the
    // card would push every row's right end (Search, ✕) out of it.
    readonly property int overlayWidth: Math.max(Backend.overlayWidth, minimumCardWidth)
    // Grows with the text: the desktop's font at the text size chosen in Settings.
    readonly property int minimumCardWidth: Math.ceil(col.Layout.minimumWidth + scroll.leftPadding + scroll.rightPadding)
                                            + 2 * card.padding
    // A height set with the bottom resize edge is fixed (content scrolls); otherwise fit the content.
    // The item pane scrolls within that height.
    readonly property int overlayHeight: Math.min(Backend.overlayMaxHeight > 0 && !devRun.fitsContent ? Backend.overlayMaxHeight : card.implicitHeight,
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
    // The item pane beside the listings, while a listing is open: it slides out to the right, the
    // card growing with it, and the card slides left with it only where the monitor's edge leaves
    // the pane no room (`placement::with_pane_left_edge`). It closes at once, with everything that
    // goes with it (its item, the lines around it, the filters' fold), rather than sliding back
    // empty. Its width follows the text size, like the listings' columns.
    readonly property var itemPane: Json.parse(Backend.itemPane, null, "item pane")
    readonly property int paneFullWidth: TextScale.pixels(360)
    // How far the pane is out, from 0 (closed) to 1.
    property real paneOut: 0
    readonly property int paneWidth: Math.round(paneOut * paneFullWidth)
    NumberAnimation { id: paneSlide; target: win; property: "paneOut"; to: 1; duration: 180; easing.type: Easing.OutCubic }
    // The filters fold away while a listing's item is open, so the overlay is about as tall as the
    // pane beside it rather than leaving it a column of empty space; they unfold again when the
    // pane closes, if they were unfolded.
    readonly property bool paneOpen: itemPane !== null
    property bool filtersWereExpanded: false
    onPaneOpenChanged: {
        if (paneOpen) {
            filtersWereExpanded = filterEditor.expanded
            filterEditor.expanded = false
            paneSlide.restart()
        } else {
            paneSlide.stop()
            paneOut = 0
            if (filtersWereExpanded)
                filterEditor.expanded = true
        }
    }
    // Everything drawn, the pane included, on the monitor (read from C++ to place a tool window).
    readonly property rect placedRect: Qt.rect(paneWidth > 0 ? Backend.withPaneLeftEdge(cardX, overlayWidth, paneWidth, monitorSize) : cardX,
                                               cardY, overlayWidth + paneWidth, overlayHeight)
    readonly property rect cardRect: coversMonitor ? placedRect : Qt.rect(0, 0, placedRect.width, placedRect.height)
    OverlayDrag { id: overlayDrag; window: win; handle: header.handle }
    // Resize for a ResizeEdge dragged dx across or dy down since the press. On the right-hand
    // side the free edge is the left one: the margin keeps the right edge in place as the
    // overlay grows.
    function dragWidth(dx) {
        const s = overlayDrag.start
        Backend.overlayWidth = Backend.draggedWidth(s.x, s.width, dx, win.monitorSize, win.minimumCardWidth)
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

    // The search spec's single values (`SpecValues`), as edited in the overlay. Rust owns the spec
    // (`EditedSpec`): edits go to Backend, which sets `Backend.spec` again with each one. Its
    // filters are the `SearchFilters` model.
    property var spec: null
    // Off while there's no spec: dropped before `spec` goes null and raised after it's set, so a
    // binding guarded by it never reads into a null spec. A binding on `spec !== null` could run
    // after the bindings it guards, which then read the fields of null.
    property bool hasSpec: false
    function loadSpec() {
        const next = Json.parse(Backend.spec, null, "search spec")
        if (next === null) hasSpec = false
        spec = next
        hasSpec = next !== null
    }
    Component.onCompleted: loadSpec()
    // A search can go out: there are filters to search with and none is running. A function, not
    // a binding: the state handler below runs before a binding on the state would follow it.
    function canSearch() { return hasSpec && Backend.overlayState !== "loading" }
    // Search was pressed while a search ran: it goes out once that one is done, so the press
    // isn't lost (still one search per press).
    property bool searchWaiting: false
    readonly property var exchange: Json.parse(Backend.exchange, null, "bulk exchange")
    readonly property var mapInfo: Json.parse(Backend.mapInfo, null, "map check")

    Connections {
        target: Backend
        // A new item: a Search pressed for the previous one's filters no longer applies.
        function onCheckChanged() { win.searchWaiting = false }
        function onSpecChanged() { win.loadSpec() }
        function onOverlayStateChanged() {
            if (win.searchWaiting && win.canSearch()) {
                win.searchWaiting = false
                Backend.search()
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
            else if (!devRun.unattended && !Backend.pinned) Backend.hideOverlay()
        }
    }
    // While the game copies an item, the keyboard is the game's (cpp/layer_shell_overlay.cpp reads
    // this); the overlay takes it back afterwards, so Esc and Space work on the new result.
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
    onVisibleChanged: if (!visible) wasActive = false

    DevRun { id: devRun }
    OverlayFrameMarks { window: win }

    // Colours come from the window's palette, the same one its controls inherit, so the card and
    // the controls always agree (SystemPalette can differ from the Quick Controls palette).
    readonly property var pal: win.palette
    AppTheme { id: theme; target: win.palette }
    // The keys that hide the overlay besides Esc. Pinned: only Esc (or ✕) closes, so Space and
    // clicking the game leave it open.
    readonly property var hideKeys: Backend.pinned ? [] : ["Space"]
    // Not in a measuring run, where a key typed elsewhere would hide the overlay mid-measure.
    Shortcut { enabled: !devRun.measuring; sequences: win.hideKeys; onActivated: Backend.hideOverlay() }
    // Esc closes what's on top: the item pane while it shows, else the overlay.
    Shortcut {
        enabled: !devRun.measuring
        sequence: "Escape"
        onActivated: win.paneOpen ? win.closePane() : Backend.hideOverlay()
    }
    // Close the item pane, handing the keyboard focus back to its listing's row, so Tab and Space
    // carry on from there rather than from the hidden pane.
    function closePane() {
        const row = Backend.openListing
        Backend.closeListing()
        listingsTable.focusRow(row)
    }

    Rectangle {
        id: card
        // Between the card's edge and its content.
        readonly property int padding: 12
        x: win.cardRect.x
        y: win.cardRect.y
        width: win.cardRect.width
        height: win.cardRect.height
        // Between the title bar and the content below it, and with the pane open, on each side of
        // the line under the title bar.
        readonly property int headerGap: 6
        readonly property int headerBottom: header.y + header.height
        // The line under the title bar, while the pane is open.
        readonly property int headerRuleY: headerBottom + headerGap
        // Where the overlay's content and the pane start, below the title bar and, with the pane
        // open, the line under it.
        readonly property int bodyTop: pane.visible ? headerRuleY + 1 + headerGap : headerBottom + headerGap
        implicitHeight: bodyTop + Math.max(col.implicitHeight, pane.visible ? pane.contentHeight : 0) + padding
        radius: 8
        color: pal.window
        border.color: pal.mid

        // The title bar, over the overlay and the item pane alike, so the two read as one window.
        OverlayHeader {
            id: header
            objectName: "overlayHeader"
            x: card.padding
            y: card.padding
            width: card.width - 2 * card.padding
            appTheme: theme
            overlayDrag: overlayDrag
            // Where the overlay is shown, so a drag follows the cursor from the first pixel even
            // while an open pane has pushed it left of its own place.
            corner: Qt.point(win.placedRect.x, win.placedRect.y)
            title: win.hasSpec ? (win.spec.class || "Item") : mapView.visible ? mapView.map.class : "Looting Glass"
            pinned: Backend.pinned
            onMoved: to => Backend.placeOverlay(to, win.overlayWidth, win.monitorSize)
            onStepsDone: Backend.saveOverlay()
            onSettingsClicked: Backend.openSettingsWindow()
            onPinToggled: pinned => {
                Backend.pinned = pinned
                Backend.saveOverlay()
            }
            onCloseClicked: Backend.hideOverlay()
        }
        Rectangle {
            visible: pane.visible
            y: card.headerRuleY
            width: parent.width
            height: 1
            color: pal.mid
        }

        ScrollView {
            id: scroll
            anchors { fill: parent; margins: card.padding; topMargin: card.bodyTop
                      rightMargin: card.padding + win.paneWidth }
            contentWidth: availableWidth

            ColumnLayout {
                id: col
                width: parent.width
                spacing: 6

                Label {
                    visible: Backend.overlayState !== "error"
                    text: Backend.title
                    font.pointSize: TextScale.points(11)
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
                    Chip { appTheme: theme; accent: true; text: SearchFilters.enabledCount + " of " + SearchFilters.count + " filters" }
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
                    id: filterEditor
                    objectName: "filterEditor"
                    appTheme: theme
                    spec: win.spec
                    hasSpec: win.hasSpec
                    filters: SearchFilters
                    Layout.fillWidth: true
                    onFilterToggled: index => Backend.toggleFilter(index)
                    onBoundSet: (index, bound, value) => Backend.setBound(index, bound, value)
                    onBoundCleared: (index, bound) => Backend.clearBound(index, bound)
                    onBaseToggled: Backend.toggleBase()
                    onCorruptedSearchClicked: Backend.stepCorruptedSearch()
                    onIdentifiedSearchClicked: Backend.stepIdentifiedSearch()
                    onRarityChosen: rarity => Backend.chooseRarity(rarity)
                    onSellersClicked: Backend.toggleSellers()
                }
                ResultActions {
                    visible: Backend.overlayState !== "error"
                    Layout.fillWidth: true
                    appTheme: theme
                    status: Backend.copying ? "Copying the item…"
                            : Backend.overlayState === "loading"
                            ? (Backend.rateWait > 0 ? "Rate limit: waiting " + Backend.rateWait + " s…"
                               : win.hasSpec ? "Searching…" : "Preparing…")
                            : Backend.overlayState === "ready" ? "Choose the filters, then Search"
                            : Backend.edited ? "Filters changed"
                            : (Backend.overlayState === "result" ? Backend.message : "")
                    busy: Backend.copying || Backend.overlayState === "loading"
                    searchDue: Backend.edited || Backend.overlayState === "ready"
                    suggestion: Backend.suggestion
                    infoLabel: Backend.infoLabel
                    infoUrl: Backend.infoUrl
                    tradeUrl: Backend.tradeUrl
                    spec: win.hasSpec ? win.spec : null
                    onWidenToggled: Backend.toggleWidened()
                    // A press while a search runs is sent once that one is done.
                    onSearchClicked: {
                        if (win.canSearch()) Backend.search()
                        else if (win.hasSpec) win.searchWaiting = true
                    }
                }
                ListingsTable {
                    id: listingsTable
                    appTheme: theme
                    listings: Listings
                    searched: Backend.overlayState === "result"
                    blurSellers: devRun.hidesPrivate
                    openRow: Backend.openListing
                    Layout.fillWidth: true
                    onListingClicked: row => Backend.clickListing(row)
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
        // After the overlay's own part, so Tab reaches the pane's Hide last. Laid out at its full
        // width while it slides out, so its text doesn't rewrap on the way; this slot shows as much
        // of it as is out.
        Item {
            x: win.overlayWidth
            width: win.paneWidth
            height: parent.height
            clip: true
            ItemPane {
                id: pane
                appTheme: theme
                item: win.itemPane
                mods: PaneMods
                x: card.padding
                y: card.bodyTop
                width: win.paneFullWidth - 2 * card.padding
                height: parent.height - card.bodyTop - card.padding
                onHideClicked: win.closePane()
            }
        }
        // Between the pane and the overlay's own part.
        Rectangle {
            visible: pane.visible
            x: win.overlayWidth - 1
            width: 1
            // From under the line under the title bar.
            y: card.headerRuleY + 1
            height: parent.height - y
            color: pal.mid
        }

        // Resize handles on the free edges (the other edges sit against the screen).
        ResizeEdge {
            horizontal: true
            overlayDrag: overlayDrag
            accent: pal.highlight
            x: win.side === 1 ? 0 : win.overlayWidth - width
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
            x: 0
            width: win.overlayWidth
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
            x: win.side === 1 ? 0 : win.overlayWidth - width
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

    // LOOTINGGLASS_SNAPSHOT: pictures of the windows.
    Loader {
        active: devRun.snapshot
        sourceComponent: Snapshotter {
            dir: Backend.snapshotDir
            overlay: win
            overlayCard: card
            settingsWindow: settings
            manualWindow: manual
            currencyWindow: currency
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

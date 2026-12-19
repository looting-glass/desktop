import QtQuick
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// LOOTINGGLASS_SNAPSHOT: pictures of the windows for docs/screenshots, saved in `dir` once the
// demo price check's result is on screen: the overlay (or the map check), the overlay with its
// first listing's item open (not for a map check, which has no listings), the manual check, the
// currency window and the Settings pages, then the app quits. Each step sets a window up and
// waits until what it shows has arrived and stopped changing, then saves a picture of it. A step
// that doesn't get there in time, or a picture that can't be saved, ends the run with exit code 1
// and says which.
Item {
    id: snapshotter
    required property string dir
    required property Window overlay
    required property Item overlayCard
    // The other windows' LazyWindows.
    required property var settingsWindow
    required property var manualWindow
    required property var currencyWindow

    // How long a window draws nothing new before it counts as settled, for prices and icons that
    // arrive after it shows. Shorter than half a cursor blink (a frame each time), or a window
    // with a text cursor would never settle.
    readonly property int settleMs: 300
    // How long a step may take before the run gives up on it.
    readonly property int stepLimitMs: 15000

    property var steps: []
    property int step: -1
    readonly property var current: step >= 0 && step < steps.length ? steps[step] : null
    property double lastFrame: 0
    property double stepStarted: 0

    // `window` is set up by `prepare` and pictured once `ready()` and settled: `item` saved as
    // `file` (no file: a step that only sets up).
    function plan() {
        const first = q => Json.parse(Market.bestMatch(q), null, "item")
        const settingsShot = (file, page, height, appearance) => ({
            window: settingsWindow.window(), item: settingsWindow.window().content, file: file,
            prepare: () => {
                const w = settingsWindow.window()
                // Its own width, which fits the widest page; a height given at the 10-point font, but
                // no less than the pages and footer need.
                w.height = Math.max(TextScale.pixels(height || 440), w.minimumHeight)
                // Showing loads the config, which the appearance preview goes back to.
                w.show()
                w.showPage(page)
                w.previewAppearance(appearance || null)
            },
            // What Settings fetches when it opens (the leagues, the shortcuts) arrives while it
            // settles, or not at all (no network).
            ready: () => settingsWindow.window().visible,
        })
        const mapCheck = Backend.mapInfo !== ""
        const itemPane = { window: overlay, item: overlayCard, file: "item-pane.png",
                           prepare: () => Backend.clickListing(0),
                           ready: () => Backend.itemPane !== "" && PaneMods.count > 0 }
        return [
            { window: overlay, item: overlayCard,
              file: mapCheck ? "map-check.png" : "overlay.png",
              prepare: () => logPalette(),
              // A map check's stash search is built after the result.
              ready: () => Json.parse(Backend.mapInfo, {}, "map check").search !== null },
            ...(mapCheck ? [] : [itemPane]),
            { window: manualWindow.window(), item: manualWindow.window().content, file: "manual-check.png",
              prepare: () => {
                  const w = manualWindow.window()
                  w.fill(Backend.demoText)
                  w.show()
                  // Pictured as the window looks when the text isn't being edited: no focus
                  // frame, no cursor.
                  w.content.forceActiveFocus()
              },
              ready: () => true },
            // The history loads when the window opens; then 300 exalted into divine.
            { window: currencyWindow.window(), prepare: () => currencyWindow.window().show(),
              ready: () => !Market.busy && first("divine orb") !== null },
            { window: currencyWindow.window(), item: currencyWindow.window().content, file: "currency-window.png",
              prepare: () => currencyWindow.window().fill(300, first("exalted orb"), first("divine orb")),
              ready: () => !Market.busy && Market.conversion !== "" },
            settingsShot("settings-game.png", "Game"),
            settingsShot("settings-trade.png", "Trade"),
            settingsShot("settings-appearance.png", "Appearance"),
            // Colours unlike the built-in themes', to show a theme of your own.
            settingsShot("settings-custom-theme.png", "Appearance", 0,
                         { theme: "custom", mode: "system", colors: "lg1:1f1a17,e8833a,3fb5a8", text_size: "medium" }),
            // Tall enough for General, all three sections of keys and a chat command of your own.
            settingsShot("settings-shortcuts.png", "Shortcuts", 860),
            settingsShot("settings-about.png", "About"),
        ]
    }

    // The palette in use, to diagnose colours on other platforms from the snapshot log.
    function logPalette() {
        const p = overlay.palette
        console.warn("snapshot: palette", ["window", "windowText", "base", "alternateBase", "text",
            "button", "buttonText", "highlight", "highlightedText", "mid", "light", "dark",
            "midlight", "shadow", "placeholderText"].map(r => r + "=" + p[r]).join(" "))
    }

    function next() {
        step++
        if (current === null) {
            settingsWindow.window().previewAppearance(null)
            console.warn("snapshot: all saved")
            Qt.quit()
            return
        }
        current.prepare()
        lastFrame = stepStarted = Date.now()
        settled.start()
    }

    function save() {
        const shot = current
        const grabbing = shot.item.grabToImage(r => {
            if (!r.saveToFile(dir + "/" + shot.file))
                return fail("couldn't write " + dir + "/" + shot.file)
            console.warn("snapshot: " + shot.file + " saved")
            next()
        })
        if (!grabbing)
            fail(shot.file + ": nothing to picture (window not shown?)")
    }

    function fail(why) {
        settled.stop()
        console.warn("snapshot failed at step " + step + ": " + why)
        Qt.exit(1)
    }

    Connections {
        target: snapshotter.current ? snapshotter.current.window : null
        function onFrameSwapped() { snapshotter.lastFrame = Date.now() }
    }
    // Checks whether the current window has arrived and settled.
    Timer {
        id: settled
        interval: 50
        repeat: true
        onTriggered: {
            const shot = snapshotter.current
            if (Date.now() - snapshotter.stepStarted > snapshotter.stepLimitMs)
                return snapshotter.fail((shot.file || "setting up") + ": not ready or never settled")
            if (!shot.ready() || Date.now() - snapshotter.lastFrame < snapshotter.settleMs) return
            stop()
            if (shot.file) snapshotter.save()
            else snapshotter.next()
        }
    }

    Connections {
        target: Backend
        function onOverlayStateChanged() {
            if (Backend.overlayState === "result" && snapshotter.step < 0) {
                snapshotter.steps = snapshotter.plan()
                snapshotter.next()
            }
        }
    }
}

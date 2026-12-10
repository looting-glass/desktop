import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// Settings → Game: the game to price check against, each game's league, where item info opens and
// whether the map check is on. Edits stay here until Settings saves them: load() takes the
// config, store() writes the page's settings into it.
FormPage {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Game"
    readonly property url navIcon: "image://bundled/qml/icons/nav-game.svg"
    // The leagues to pick from, by game: { poe1: [...], poe2: [...] }.
    property var leagues: ({})
    // Path of Exile 2 is picked.
    readonly property bool poe2: game.currentIndex === 1
    readonly property alias mapCheck: mapCheckOn.checked
    // The game was picked here since Settings opened. Until then the page follows the app's
    // game, which a price check switches by itself (`detect`), so a Save of anything else
    // doesn't switch it back.
    property bool gamePicked: false
    // The saved leagues, which the boxes go back to when the list of leagues arrives.
    property var savedLeagues: ({ poe1: "", poe2: "" })
    readonly property var infoSites: ["poedb", "wiki"]

    function load(cfg) {
        gamePicked = false
        followGame(cfg.game === "poe2")
        mapCheckOn.checked = cfg.map_check.enabled
        savedLeagues = { poe1: cfg.poe1.league, poe2: cfg.poe2.league }
        showSavedLeagues()
        infoSite.currentIndex = Math.max(0, infoSites.indexOf(cfg.links.site))
    }

    function store(cfg) {
        cfg.game = poe2 ? "poe2" : "poe1"
        cfg.poe1.league = league1.editText.trim() || "Standard"
        cfg.poe2.league = league2.editText.trim() || "Standard"
        cfg.links.site = infoSites[infoSite.currentIndex]
        cfg.map_check.enabled = mapCheckOn.checked
        savedLeagues = { poe1: cfg.poe1.league, poe2: cfg.poe2.league }
    }

    // The app's game changed (true for PoE 2): shown, unless the player picked one here.
    function followGame(isPoe2) {
        if (!gamePicked) game.currentIndex = isPoe2 ? 1 : 0
    }

    function showSavedLeagues() {
        showLeague(league1, savedLeagues.poe1)
        showLeague(league2, savedLeagues.poe2)
    }
    // Picks `value` in the box's list, or types it when the list doesn't have it (a private
    // league, or the list hasn't arrived).
    function showLeague(box, value) {
        const i = box.find(value)
        if (i >= 0) box.currentIndex = i
        else box.editText = value
    }

    FormLabel { text: "Price check against:" }
    ComboBox {
        id: game
        objectName: "game"
        model: ["Path of Exile", "Path of Exile 2"]
        onActivated: page.gamePicked = true
        Layout.preferredWidth: TextScale.pixels(260)
    }
    FormLabel { text: "PoE 1 league:" }
    ComboBox {
        id: league1
        objectName: "league1"
        editable: true
        model: page.leagues.poe1 || []
        // A new list resets the box: back to the saved league, once the box has the list.
        onModelChanged: page.showLeague(this, page.savedLeagues.poe1)
        Layout.preferredWidth: TextScale.pixels(260)
    }
    FormLabel { text: "PoE 2 league:" }
    ComboBox {
        id: league2
        objectName: "league2"
        editable: true
        model: page.leagues.poe2 || []
        onModelChanged: page.showLeague(this, page.savedLeagues.poe2)
        Layout.preferredWidth: TextScale.pixels(260)
    }
    FormLabel { text: "Item info opens:" }
    ComboBox {
        id: infoSite
        // Per game: poedb.tw / poe2db.tw, poewiki.net / poe2wiki.net.
        model: ["poedb", "Community wiki"]
        Layout.preferredWidth: TextScale.pixels(260)
    }
    FormLabel { text: "Map check:" }
    LgCheckBox {
        id: mapCheckOn
        text: "Highlight deadly and annoying map and waystone mods"
    }
}

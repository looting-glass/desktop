import QtQuick
import QtTest
import "../../qml"

// Settings → Game: loads and stores its part of the config, and follows the app's game until the
// player picks one.
Item {
    width: 600
    height: 300

    function config() {
        return {
            game: "poe1", map_check: { enabled: true }, links: { site: "wiki" },
            poe1: { league: "Mercenaries" }, poe2: { league: "Standard" },
        }
    }

    GamePage {
        id: page
        anchors.fill: parent
        leagues: ({ poe1: ["Standard", "Mercenaries"], poe2: ["Standard"] })
    }

    TestCase {
        name: "GamePage"
        when: windowShown

        function init() {
            // A fresh window: no league picked or typed yet.
            for (const box of [findChild(page, "league1"), findChild(page, "league2")]) {
                box.currentIndex = -1
                box.editText = ""
            }
            page.gamePicked = false
            page.load(config())
        }

        function test_what_is_loaded_is_stored_back() {
            const cfg = config()
            cfg.game = ""
            cfg.links.site = ""
            page.store(cfg)
            compare(cfg.game, "poe1")
            compare(cfg.poe1.league, "Mercenaries")
            compare(cfg.links.site, "wiki")
            verify(cfg.map_check.enabled)
        }

        function test_a_league_not_in_the_list_is_kept_as_typed() {
            const cfg = config()
            cfg.poe2.league = "Private league (PL123)"
            page.load(cfg)
            page.store(cfg)
            compare(cfg.poe2.league, "Private league (PL123)")
        }

        function test_an_empty_league_is_standard() {
            const box = findChild(page, "league1")
            box.editText = "  "
            const cfg = config()
            page.store(cfg)
            compare(cfg.poe1.league, "Standard")
        }

        function test_the_saved_leagues_stay_when_the_list_arrives() {
            const cfg = config()
            cfg.poe2.league = "Private league (PL123)"
            page.leagues = {}
            page.load(cfg)
            // As when Settings opens: the leagues are fetched after the config is loaded.
            page.leagues = { poe1: ["Hardcore", "Standard", "Mercenaries"], poe2: ["Standard"] }
            compare(findChild(page, "league1").currentText, "Mercenaries")
            const stored = config()
            page.store(stored)
            compare(stored.poe1.league, "Mercenaries")
            compare(stored.poe2.league, "Private league (PL123)")
        }

        function test_the_game_box_shows_its_whole_text() {
            const box = findChild(page, "game")
            for (let i = 0; i < box.count; i++) {
                box.currentIndex = i
                verify(box.contentItem.contentWidth <= box.contentItem.width, box.currentText)
            }
        }

        function test_follows_the_game_until_one_is_picked() {
            page.followGame(true)
            verify(page.poe2, "a price check on PoE 2 switched the app's game")
            page.gamePicked = true
            page.followGame(false)
            verify(page.poe2, "the player's pick stays")
            page.load(config())
            verify(!page.poe2, "reopening starts from the saved game again")
        }
    }
}

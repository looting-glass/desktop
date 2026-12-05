import QtQuick
import QtTest
import "../../qml"

// Settings → Maps: each game's marked mods, edited until Save, and the stash search they make.
Item {
    width: 600
    height: 500

    function config() {
        return {
            poe1: { map_check: { deadly: ["#% more Monster Life"], annoying: [] } },
            poe2: { map_check: { deadly: [], annoying: ["Area contains a Mirage"] } },
        }
    }

    MapsPage {
        id: page
        anchors.fill: parent
        appTheme: TestTheme {}
    }

    SignalSpy { id: copies; target: page; signalName: "copyStashSearch" }

    TestCase {
        name: "MapsPage"
        when: windowShown

        function init() {
            page.poe2 = false
            page.load(config())
            copies.clear()
        }

        function addMark(line, button) {
            const field = findChild(page, "newMod")
            field.text = line
            mouseClick(findChild(page, button))
        }

        function test_a_typed_mod_covers_every_roll() {
            addMark("Monsters reflect 18% of Elemental Damage", "markDeadly")
            compare(page.marks.poe1.deadly, ["#% more Monster Life", "Monsters reflect #% of Elemental Damage"])
            compare(findChild(page, "newMod").text, "", "the field is ready for the next")
        }

        function test_marks_switch_and_go() {
            page.setMark("#% more Monster Life", "annoying")
            compare(page.marks.poe1, { deadly: [], annoying: ["#% more Monster Life"] })
            page.setMark("#% more Monster Life", "")
            compare(page.marks.poe1, { deadly: [], annoying: [] })
        }

        function test_each_game_keeps_its_own_marks() {
            page.poe2 = true
            addMark("Monsters have 30% increased Area of Effect", "markAnnoying")
            compare(page.marks.poe2.annoying, ["Area contains a Mirage", "Monsters have #% increased Area of Effect"])
            compare(page.marks.poe1.deadly, ["#% more Monster Life"], "PoE 1's are untouched")
        }

        function test_marks_are_stored_only_when_saved() {
            const saved = config()
            page.setMark("#% more Monster Life", "")
            compare(saved.poe1.map_check.deadly, ["#% more Monster Life"], "loading copied the marks")
            page.store(saved)
            compare(saved.poe1.map_check.deadly, [])
        }

        function test_copy_asks_for_the_shown_games_search() {
            page.poe2 = true
            page.setMark("Monsters are Hexproof", "deadly")
            mouseClick(findChild(page, "copyStashSearch"))
            compare(copies.count, 1)
            compare(copies.signalArguments[0][0], 1)
            compare(copies.signalArguments[0][1], ["Monsters are Hexproof"])
        }

        function test_a_search_with_nothing_to_copy_says_why() {
            page.showStashSearch({ text: "", how_to: "Paste it.", notice: "Mark a mod deadly first.", warn: true })
            compare(findChild(page, "stashSearchNotice").text, "Mark a mod deadly first.")
        }
    }
}

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// Settings → Maps: the marked mods of the game picked on the Game page (PoE 1 maps, PoE 2
// waystones), and the stash search they make. Edits stay here until Settings saves them: load()
// takes the config, store() writes both games' marks into it.
ColumnLayout {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Maps"
    readonly property url navIcon: "image://bundled/qml/icons/nav-maps.svg"
    // Listed while the map check is on.
    property bool listed: true
    // The window's AppTheme, for the signal and faded colours.
    required property var appTheme
    // Path of Exile 2 is picked on the Game page.
    property bool poe2: false
    // Each game's marks: { poe1: { deadly: [...], annoying: [...] }, poe2: … }, by mod template
    // (numbers as `#`).
    property var marks: ({ poe1: { deadly: [], annoying: [] }, poe2: { deadly: [], annoying: [] } })
    readonly property string game: poe2 ? "poe2" : "poe1"
    readonly property var shown: marks[game]
    // Copy stash search was pressed: a search that leaves out `deadly`, for the game picked
    // (0 for PoE 1, 1 for PoE 2). Settings answers with showStashSearch().
    signal copyStashSearch(int game, var deadly)
    spacing: 8

    function load(cfg) {
        const copy = m => ({ deadly: m.deadly.slice(), annoying: m.annoying.slice() })
        marks = { poe1: copy(cfg.poe1.map_check), poe2: copy(cfg.poe2.map_check) }
    }

    function store(cfg) {
        for (const game of ["poe1", "poe2"]) {
            cfg[game].map_check.deadly = marks[game].deadly
            cfg[game].map_check.annoying = marks[game].annoying
        }
    }

    // Marks `template` "deadly", "annoying" or "" (none) in the shown game.
    function setMark(template, level) {
        const m = {
            deadly: shown.deadly.filter(t => t !== template),
            annoying: shown.annoying.filter(t => t !== template),
        }
        if (level === "deadly" || level === "annoying") m[level].push(template)
        const next = Object.assign({}, marks)
        next[game] = m
        marks = next
    }

    // A mod line as typed, as the mark for every roll of it: numbers become `#`.
    function template(line) {
        return line.trim().replace(/\d+(\.\d+)?/g, "#")
    }

    // The search Copy stash search asked for (`map_check_ui::SearchView`): onto the clipboard,
    // with when and how to paste it, then anything it leaves out.
    function showStashSearch(search) {
        if (search.text !== "")
            clipboard.put(search.text)
        stashSearchNotice.text = search.text !== "" ? (search.how_to + " " + search.notice).trim() : search.notice
        stashSearchNotice.color = search.warn ? appTheme.caution : appTheme.secondaryText
    }
    Clipboard { id: clipboard }

    Label { text: page.poe2 ? "Marked waystone mods (PoE 2)" : "Marked map mods (PoE 1)"; font.bold: true }
    Label {
        text: "A price check on a map or waystone colours these mods. Mark them from the overlay by clicking a mod, or paste a mod line here. Each game keeps its own marks: pick the game on the Game page."
        wrapMode: Text.Wrap
        color: page.appTheme.secondaryText
        Layout.fillWidth: true
    }
    RowLayout {
        spacing: 8
        TextField {
            id: newMod
            objectName: "newMod"
            placeholderText: "e.g. Monsters reflect 18% of Elemental Damage"
            Layout.fillWidth: true
        }
        Button {
            objectName: "markDeadly"
            text: "Deadly"
            enabled: newMod.text.trim() !== ""
            onClicked: { page.setMark(page.template(newMod.text), "deadly"); newMod.clear() }
        }
        Button {
            objectName: "markAnnoying"
            text: "Annoying"
            enabled: newMod.text.trim() !== ""
            onClicked: { page.setMark(page.template(newMod.text), "annoying"); newMod.clear() }
        }
    }
    ScrollView {
        Layout.fillWidth: true
        Layout.fillHeight: true
        contentWidth: availableWidth
        ColumnLayout {
            width: parent.width
            spacing: 2
            Repeater {
                model: page.shown.deadly.map(t => [t, "deadly"]).concat(page.shown.annoying.map(t => [t, "annoying"]))
                RowLayout {
                    id: markRow
                    required property var modelData
                    readonly property string template: modelData[0]
                    readonly property bool deadly: modelData[1] === "deadly"
                    Layout.fillWidth: true
                    spacing: 8
                    Label {
                        text: markRow.deadly ? "DEADLY" : "ANNOYING"
                        font.pointSize: TextScale.points(8)
                        font.bold: true
                        color: markRow.deadly ? page.appTheme.danger : page.appTheme.caution
                        Layout.preferredWidth: TextScale.pixels(70)
                    }
                    Label { text: markRow.template; elide: Text.ElideRight; Layout.fillWidth: true }
                    ToolButton {
                        objectName: "switchMark"
                        text: markRow.deadly ? "Annoying" : "Deadly"
                        onClicked: page.setMark(markRow.template, markRow.deadly ? "annoying" : "deadly")
                    }
                    ToolButton {
                        objectName: "removeMark"
                        text: "Remove"
                        onClicked: page.setMark(markRow.template, "")
                    }
                }
            }
            Label {
                visible: page.shown.deadly.length + page.shown.annoying.length === 0
                text: "No marked mods yet."
                color: page.appTheme.faintText
            }
        }
    }
    // A search for the game's stash or vendor (Ctrl+F) that highlights everything without a
    // deadly mod (`stash_search.rs`).
    RowLayout {
        spacing: 8
        Layout.fillWidth: true
        Button {
            objectName: "copyStashSearch"
            text: "Copy stash search"
            onClicked: {
                stashSearchNotice.text = ""
                page.copyStashSearch(page.poe2 ? 1 : 0, page.shown.deadly)
            }
        }
        Label {
            id: stashSearchNotice
            objectName: "stashSearchNotice"
            wrapMode: Text.Wrap
            color: page.appTheme.secondaryText
            Layout.fillWidth: true
        }
    }
}

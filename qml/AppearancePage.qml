import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import dev.lootingglass
import "json.js" as Json
import "textScale.js" as TextScale

// Settings → Appearance: theme tiles, a preset's light or dark variant, the theme code to share
// it and the text size, and on the right a preview in the colours chosen, with Custom's colour
// fields below it.
// Edits stay here until Settings saves them: load() takes the config's [appearance],
// appearance() gives it back.
RowLayout {
    id: page
    // In the Settings sidebar.
    readonly property string title: "Appearance"
    readonly property url navIcon: "image://bundled/qml/icons/nav-appearance.svg"
    spacing: 20

    // The Settings window's colours (AppTheme), for this page's own text.
    required property var appTheme

    // Applies a saved theme that needs a restart (see `theme::Theme::follows_desktop`).
    signal saveAndRestart()

    readonly property var modes: [["system", "Auto"], ["light", "Light"], ["dark", "Dark"]]
    // `TextSize`'s names, with the label and tooltip of each.
    readonly property var textSizes: [
        { name: "small", label: "S", tip: "Small" },
        { name: "medium", label: "M", tip: "Medium: your desktop's font" },
        { name: "large", label: "L", tip: "Large" },
        { name: "extra-large", label: "XL", tip: "Extra large" },
    ]
    property string themeId: "system"
    property string mode: "system"
    property string colors: ""
    property string textSize: "medium"

    // The preview for a theme Rust's answer couldn't be read for: no colours to show, and an error,
    // so Settings won't save it.
    readonly property var unreadablePreview: ({
        looks: { light: { swatches: noSwatches }, dark: { swatches: noSwatches } },
        error: "The theme couldn't be read.",
    })
    readonly property var noSwatches: ({ background: "", accent: "", selectionBar: "" })
    readonly property var preview: Json.parse(Backend.themePreview(JSON.stringify(appearance())), unreadablePreview, "theme preview")
    readonly property var look: appTheme.dark ? preview.looks.dark : preview.looks.light
    // Why the theme code can't be used, or empty; Settings won't save until it's fixed.
    readonly property string error: preview.error || ""
    // Why Save and restart couldn't restart, or empty.
    property string restartError: ""
    readonly property bool custom: themeId === "custom"
    readonly property bool preset: !custom && themeId !== "system"

    function appearance() {
        return { theme: themeId, mode: mode, colors: colors, text_size: textSize }
    }

    function load(a) {
        themeId = a.theme
        mode = a.mode
        colors = a.colors
        textSize = a.text_size
        showColors()
    }

    function shownCode() {
        const s = look.swatches
        return Backend.themeCode(s.background, s.accent, s.selectionBar)
    }

    // Fills the colour fields from what's shown.
    function showSwatches() {
        background.text = look.swatches.background
        accent.text = look.swatches.accent
        selectionBar.text = look.swatches.selectionBar
    }

    // The colour fields and the theme code, after anything but typing in them changed the theme.
    function showColors() {
        showSwatches()
        code.text = custom ? colors : shownCode()
    }

    function chooseTheme(id) {
        // Custom starts from the colours shown, unless it has working colours of its own.
        const own = Json.parse(Backend.themePreview(JSON.stringify({ theme: "custom", mode: mode, colors: colors })),
                               unreadablePreview, "theme preview")
        if (id === "custom" && own.error !== null)
            colors = shownCode()
        themeId = id
        showColors()
    }

    function editColor() {
        const c = Backend.themeCode(background.text, accent.text, selectionBar.text)
        if (c === "")
            return
        colors = c
        code.text = c
    }

    function pickColor(field) {
        picker.target = field
        picker.selectedColor = field.value
        picker.open()
    }

    component SectionLabel: Label {
        font.pointSize: TextScale.points(8)
        font.bold: true
        font.capitalization: Font.AllUppercase
        color: page.appTheme.secondaryText
    }

    ColorDialog {
        id: picker
        property var target
        title: "Choose a colour"
        onAccepted: {
            target.text = selectedColor.toString()
            page.editColor()
        }
    }

    ColumnLayout {
        Layout.alignment: Qt.AlignTop
        Layout.topMargin: 8
        spacing: 8

        SectionLabel { text: "Theme" }
        GridLayout {
            columns: 3
            columnSpacing: 8
            rowSpacing: 10
            Repeater {
                model: page.preview.choices
                ThemeTile {
                    required property var modelData
                    label: modelData.label
                    swatches: modelData.swatches ? (page.appTheme.dark ? modelData.swatches.dark : modelData.swatches.light) : null
                    editable: modelData.id === "custom"
                    chosen: page.themeId === modelData.id
                    onClicked: page.chooseTheme(modelData.id)
                }
            }
        }

        RowLayout {
            visible: page.preset
            Layout.topMargin: 4
            spacing: 4
            Label { text: "Variant:"; Layout.rightMargin: 4 }
            Repeater {
                model: page.modes
                Button {
                    required property var modelData
                    text: modelData[1]
                    highlighted: page.mode === modelData[0]
                    ToolTip.visible: hovered && modelData[0] === "system"
                    ToolTip.text: "Light or dark, following the system"
                    onClicked: { page.mode = modelData[0]; page.showColors() }
                }
            }
        }

        SectionLabel { text: "Theme code"; visible: themeId !== "system"; Layout.topMargin: 6 }
        RowLayout {
            visible: themeId !== "system"
            spacing: 6
            TextField {
                id: code
                font.family: "monospace"
                selectByMouse: true
                Layout.preferredWidth: TextScale.pixels(200)
                // A pasted or typed code becomes the custom colours.
                onTextEdited: {
                    page.themeId = "custom"
                    page.colors = text.trim()
                    if (page.error === "")
                        page.showSwatches()
                }
            }
            Button {
                text: "Copy"
                onClicked: { code.selectAll(); code.copy(); code.deselect() }
            }
        }
        Label {
            visible: page.error !== ""
            text: page.error
            color: page.look.danger
            wrapMode: Text.Wrap
            Layout.preferredWidth: TextScale.pixels(268)
        }
        Label {
            visible: themeId !== "system" && page.error === ""
            text: "Share the code, or paste someone's here to use their theme."
            color: page.appTheme.secondaryText
            wrapMode: Text.Wrap
            Layout.preferredWidth: TextScale.pixels(268)
        }

        SectionLabel { text: "Text size"; Layout.topMargin: 6 }
        RowLayout {
            spacing: 4
            Repeater {
                model: page.textSizes
                Button {
                    required property var modelData
                    objectName: "textSize-" + modelData.name
                    text: modelData.label
                    // As narrow as the letters need, so the row fits the column beside the preview.
                    Layout.preferredWidth: TextScale.pixels(48)
                    highlighted: page.textSize === modelData.name
                    ToolTip.visible: hovered
                    ToolTip.text: modelData.tip
                    onClicked: page.textSize = modelData.name
                }
            }
        }

        ColumnLayout {
            visible: page.preview.needsRestart
            Layout.topMargin: 6
            spacing: 6
            Label {
                text: themeId === "system"
                    ? "Your desktop's colours take effect after Looting Glass restarts."
                    : "Looting Glass's own themes take effect after it restarts."
                wrapMode: Text.Wrap
                Layout.preferredWidth: TextScale.pixels(268)
            }
            Button { text: "Save and restart"; onClicked: page.saveAndRestart() }
            Label {
                visible: page.restartError !== ""
                text: page.restartError
                color: page.look.danger
                wrapMode: Text.Wrap
                Layout.preferredWidth: TextScale.pixels(268)
            }
        }
    }

    ColumnLayout {
        Layout.alignment: Qt.AlignTop
        Layout.topMargin: 8
        spacing: 8

        SectionLabel { text: "Preview" }
        ThemePreview { look: page.look }

        SectionLabel { text: "Colours"; visible: page.custom; Layout.topMargin: 6 }
        ColorField { id: background; label: "Background"; visible: page.custom; onEdited: page.editColor(); onPick: page.pickColor(this) }
        ColorField { id: accent; label: "Accent"; visible: page.custom; onEdited: page.editColor(); onPick: page.pickColor(this) }
        ColorField { id: selectionBar; label: "Selection bar"; visible: page.custom; onEdited: page.editColor(); onPick: page.pickColor(this) }
    }
}

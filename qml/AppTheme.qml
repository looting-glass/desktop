import QtQuick
import dev.lootingglass
import "json.js" as Json
import "colors.js" as Colors

// A window's colours for the theme chosen under Settings → Appearance (Backend.themeLooks): the
// palette, the faded text colours, the selection bar and the signal colours, for the system's
// current light or dark mode. With the System theme the palette stays the desktop's own; the
// rest still comes from here. Setting the window's palette also overrides Windows' per-control
// colours. Use inside a window: AppTheme { id: theme; target: win.palette }
QtObject {
    required property var target

    // Whether the system is in dark mode. Where it doesn't say (Qt reports Unknown, e.g. on
    // Hyprland without a colour-scheme setting), the desktop's own window colour decides.
    readonly property SystemPalette desktop: SystemPalette {}
    readonly property bool dark: Qt.styleHints.colorScheme === Qt.ColorScheme.Unknown
        ? desktop.window.hslLightness < 0.5
        : Qt.styleHints.colorScheme === Qt.ColorScheme.Dark

    readonly property var looks: Json.parse(Backend.themeLooks, { light: unreadable, dark: unreadable }, "theme")
    // For looks that can't be read: the desktop's palette, faded text, and Breeze's signal colours,
    // so every text stays readable.
    readonly property var unreadable: ({ secondaryText: 0.7, faintText: 0.5, danger: "#da4453", caution: "#f67400", positive: "#27ae60" })
    readonly property var look: dark ? looks.dark : looks.light
    readonly property var palette: look.palette

    // The desktop's icon theme (KDE) is drawn for its colour scheme, so only Breeze, which keeps
    // that scheme, uses it; Fusion gets the bundled monochrome icons, tinted with the text colour.
    readonly property bool desktopIcons: Backend.breezeStyle
    // The `icon.color` for a button's icon: bundled icons are tinted with the text colour, the
    // desktop's bring their own.
    readonly property var iconTint: desktopIcons ? undefined : target.windowText
    readonly property color secondaryText: shade(look.secondaryText)
    readonly property color faintText: shade(look.faintText)
    readonly property color selectionBar: look.selectionBar || target.highlight
    readonly property color danger: look.danger
    readonly property color caution: look.caution
    readonly property color positive: look.positive
    // PoE 1's socket colours by their letter, and its links': the game's own, which say what gems
    // fit, so like an item's art they stay the same in every theme.
    readonly property var socketColours: ({ R: "#c0392b", G: "#5a9e32", B: "#3f6fd1", W: "#e6e6e6", A: "#2b2b38", DV: "#8a6a3b" })
    readonly property color linkColour: "#c8a060"

    onLookChanged: apply()
    Component.onCompleted: apply()

    // A button's bundled icon (its `icon.source`), by its path in the QML module, such as
    // "qml/icons/pin.svg". Breeze draws button icons itself, from the file. Fusion draws them with
    // Qt Quick's own image item, which would load every installed image format plugin to read a
    // file, so it gets them from the BundledSvgs provider (cpp/bundled_svgs.h), like every other
    // icon in the app.
    function iconSource(path) {
        return desktopIcons ? Qt.resolvedUrl("../" + path) : "image://bundled/" + path
    }

    // A theme's faded text colour (`theme::fade::Shade`), or for the System theme how far to fade
    // the desktop's text.
    function shade(s) {
        if (typeof s !== "number")
            return s
        const t = target.windowText
        return Colors.fade(t, s)
    }

    // Sets every role the theme sends (`theme::Palette`), the disabled ones included.
    function apply() {
        if (!palette)
            return
        for (const role in palette) {
            if (role === "disabled") {
                for (const disabledRole in palette.disabled)
                    target.disabled[disabledRole] = palette.disabled[disabledRole]
            } else {
                target[role] = palette[role]
            }
        }
    }
}

.pragma library

// The bundled icons (icons.qrc), resolved against this file: the app loads it from the QML module's
// resources and the Qt Quick tests from the checkout, and both find the same SVGs beside it.

// The app's own icon.
const app = Qt.resolvedUrl("../data/icons/dev.lootingglass.LootingGlass.svg")

// A bundled icon by its file name in qml/icons/: `Icons.url("close")`.
function url(name) {
    return Qt.resolvedUrl("icons/" + name + ".svg")
}

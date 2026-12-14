.pragma library
.import dev.lootingglass as LootingGlass

// Sizes for text and the columns that hold it, given as they are at the 10-point desktop font the
// layouts were drawn with (KDE's default) and scaled to the font in use, so a smaller or larger
// font (Windows' 9 points, a user's 12) keeps the proportions instead of crowding or clipping.
// The font in use is the desktop's, read once at start, times the text size chosen in Settings
// (`Backend.textScale`). A binding that calls these reads that property, so it follows a new text
// size at once; a new desktop font applies on restart.
//
//     font.pointSize: TextScale.points(8)         // 8 points at a 10-point font
//     Layout.preferredWidth: TextScale.pixels(120) // fits what 120 pixels fit at 10 points

// The smallest text, in points: scaled-down labels stay readable on a smaller desktop font.
const smallest = 7

// `atTen`, sized for a desktop font of `fontPoints` points instead of 10.
function scaled(atTen, fontPoints) {
    return atTen * fontPoints / 10
}

// The size of `font` in points. A font set in pixels has no point size (-1); at the usual 96 dpi
// a point is 4/3 of a pixel.
function pointsOf(font) {
    return font.pointSize > 0 ? font.pointSize : font.pixelSize * 0.75
}

// The font in use, in points.
function fontPoints() {
    return pointsOf(Qt.application.font) * LootingGlass.Backend.textScale
}

function points(atTen) {
    return Math.max(smallest, scaled(atTen, fontPoints()))
}

function pixels(atTen) {
    return Math.round(scaled(atTen, fontPoints()))
}

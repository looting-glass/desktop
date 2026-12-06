.pragma library

// Sizes for text and the columns that hold it, given as they are at the 10-point desktop font the
// layouts were drawn with (KDE's default) and scaled to the font in use, so a smaller or larger
// font (Windows' 9 points, a user's 12) keeps the proportions instead of crowding or clipping.
//
//     font.pointSize: TextScale.points(8)         // 8 points at a 10-point font
//     Layout.preferredWidth: TextScale.pixels(120) // fits what 120 pixels fit at 10 points

// How much bigger the font in use is than the 10 points the sizes were picked at.
function factor() {
    return Qt.application.font.pointSize / 10
}

function points(atTen) {
    return atTen * factor()
}

function pixels(atTen) {
    return Math.round(atTen * factor())
}

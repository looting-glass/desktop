.pragma library

// `color` at `alpha` opacity, for tints and stripes drawn from a theme colour:
//
//     color: Colors.fade(palette.highlight, 0.18)
function fade(color, alpha) {
    return Qt.rgba(color.r, color.g, color.b, alpha)
}

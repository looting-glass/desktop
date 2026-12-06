.pragma library

// The images in `item` and below it that have a source: its icons, whether it draws them itself
// (an IconImage) or a control does (icon.source), found without depending on the style's parts.
function withSource(item) {
    const found = []
    const walk = it => {
        if (it.status !== undefined && it.source !== undefined && it.source.toString() !== "")
            found.push(it)
        for (const child of it.children) walk(child)
    }
    walk(item)
    return found
}

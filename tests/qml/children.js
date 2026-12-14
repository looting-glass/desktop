.pragma library

// The visible items in `item` and below it whose objectName is `name`, in tree order: for a test
// that needs every one of them, where TestCase's findChild gives only the first.
function named(item, name) {
    let found = item.objectName === name && item.visible ? [item] : []
    for (const child of item.children)
        found = found.concat(named(child, name))
    return found
}

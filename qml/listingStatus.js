.pragma library

// The listing statuses a search can ask for (`config::ListingStatus`, the trade site's ids), in the
// order Settings offers them, and what the overlay's Sellers option and Settings call them.

var names = ["securable", "available", "any"]

// The default, as in Rust: instant buyout.
var defaultName = names[0]

var labels = {
    securable: "instant buyout",
    available: "instant buyout and in person",
    any: "any",
}

// As the overlay says it: "Sellers: instant buyout".
function label(status) {
    return labels[status]
}

// As Settings lists it: "Instant buyout".
function title(status) {
    const text = label(status)
    return text[0].toUpperCase() + text.slice(1)
}

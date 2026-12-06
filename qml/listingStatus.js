.pragma library

// The listing statuses a search can ask for (`config::ListingStatus`, the trade site's ids), in the
// order Settings offers them, and what the overlay's Sellers option and Settings call them.

var names = ["securable", "available", "any"]

var labels = {
    securable: "instant buyout",
    available: "instant buyout and in person",
    any: "any",
}

function label(status) {
    return labels[status]
}

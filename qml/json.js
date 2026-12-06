.pragma library

// Reads the JSON the Rust side sends the windows (`Backend`, `Market`). Empty text is "nothing
// yet" and gives `fallback` quietly. Text that doesn't parse is a bug on the Rust side: it's logged,
// naming `what`, and gives `fallback` too, so one bad value leaves the rest of the window working.
//
//     readonly property var exchange: Json.parse(Backend.exchange, null, "bulk exchange")
function parse(text, fallback, what) {
    if (!text)
        return fallback
    try {
        return JSON.parse(text)
    } catch (e) {
        console.warn(what + ": unreadable JSON (" + e.message + "): " + text.slice(0, 200))
        return fallback
    }
}

import QtQuick

// A whole-search option for a state an item can be in, such as Corrupted or Unidentified, which
// each click moves on to the next of any, no and yes (`StateSearch` in Rust). Any narrows nothing,
// so it shows off.
SearchOption {
    id: option
    // The state, as the option names it ("Corrupted").
    required property string title
    // What's searched: "any", "no" or "yes".
    required property string searched
    mark: SearchOption.Mark.Cycle
    on: option.searched !== "any"
    text: option.title + ": " + option.searched
}

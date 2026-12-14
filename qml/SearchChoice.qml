import QtQuick
import QtQuick.Controls

// A whole-search option with a few named choices, like Rarity: a chip like the others that opens
// a list of them, with the one searched checked. Any choice but `unset` narrows the search, and
// outlines the chip.
SearchOption {
    id: choice
    // What it picks, before the choice: "Rarity".
    required property string title
    // The choices' names, in the order listed.
    required property list<string> choices
    required property string current
    property string unset: "any"
    signal chosen(string name)

    text: title + ": " + current
    on: current !== unset
    mark: SearchOption.Mark.List
    // A list to pick from, not the checkbox a ToggleRow is to screen readers.
    Accessible.role: Accessible.ComboBox
    Accessible.checkable: false
    Accessible.onPressAction: toggled()
    onToggled: menu.popup(choice, 0, choice.height)

    Menu {
        id: menu
        objectName: "choices"
        // Checked as the list opens rather than bound: a click toggles a checkable item itself,
        // which would break the binding.
        onAboutToShow: {
            for (let i = 0; i < count; ++i)
                itemAt(i).checked = itemAt(i).text === choice.current
        }
        Instantiator {
            model: choice.choices
            delegate: MenuItem {
                required property string modelData
                text: modelData
                checkable: true
                onTriggered: choice.chosen(modelData)
            }
            onObjectAdded: (index, item) => menu.insertItem(index, item)
            onObjectRemoved: (index, item) => menu.removeItem(item)
        }
    }
}

pragma Singleton
import QtQuick

// Stands in for the Rust ChatCommands model (src/chat_commands_model.rs) in the QML tests, with its
// roles (id, line and keys) and calls, each changing the rows the way the model's notification
// does: a reset to load, an insertion to add, a removal to remove (ListModel's own `remove`, as
// the model's takes the same row) and one row's change to set a line.
ListModel {
    // The saved commands, from the stand-in Backend's config; their keys come with the shortcuts,
    // which a test lists itself.
    function load() {
        clear()
        for (const command of Backend.config.chat.commands)
            append({ id: command.id, line: command.line, keys: "" })
    }
    function add() { append({ id: "", line: "", keys: "" }) }
    function setLine(index, line) { setProperty(index, "line", line) }
    // The config's `chat.commands`, as JSON.
    function commands() {
        const list = []
        for (let i = 0; i < count; i++)
            list.push({ id: get(i).id, line: get(i).line })
        return JSON.stringify(list)
    }
}

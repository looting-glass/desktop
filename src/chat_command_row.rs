//! The player's own chat commands as *Settings → Shortcuts* edits them: the rows of the
//! `ChatCommands` model (`chat_commands_model.rs`) and the edits made to them, worked out here
//! where `cargo test` reaches them.

use crate::config::{ChatConfig, OwnCommand};
use crate::list_model::RowEdit;
use crate::shortcut_list::ShortcutRow;

/// One of the player's own chat commands being edited, with its keys. Nothing is null, as the QML
/// tests' stand-in, a `ListModel`, can't hold a null role: a command added here has an empty id
/// until Save gives it one (`ChatConfig::assign_ids`), and no keys until then.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatCommandRow {
    pub id: String,
    pub line: String,
    /// "F7", or empty when unassigned.
    pub keys: String,
}

impl ChatCommandRow {
    /// The rows of the saved commands in `chat`, each with its keys in `shortcuts`.
    pub fn list(chat: &ChatConfig, shortcuts: &[ShortcutRow]) -> Vec<ChatCommandRow> {
        chat.commands
            .iter()
            .map(|command| ChatCommandRow { id: command.id.clone(), line: command.line.clone(), keys: keys_of(&command.id, shortcuts) })
            .collect()
    }
}

/// The keys `shortcuts` show for the own command `id`: none for a command not saved yet, which
/// has no id and so no shortcut, or one the shortcuts haven't been listed with yet.
fn keys_of(id: &str, shortcuts: &[ShortcutRow]) -> String {
    shortcuts.iter().find(|row| row.own && !id.is_empty() && row.id == id).map(|row| row.keys.clone()).unwrap_or_default()
}

/// A new command, with an empty line, after the others.
pub fn add(rows: &[ChatCommandRow]) -> RowEdit<ChatCommandRow> {
    RowEdit::Insert(rows.len(), ChatCommandRow::default())
}

/// Delete the command at `at`; none when there's no such row.
pub fn remove(rows: &[ChatCommandRow], at: usize) -> Option<RowEdit<ChatCommandRow>> {
    Some(RowEdit::Remove(at)).filter(|edit| edit.fits(rows))
}

/// The command at `at` with `line` typed; none when there's no such row or the line is the same.
pub fn set_line(rows: &[ChatCommandRow], at: usize, line: &str) -> Option<RowEdit<ChatCommandRow>> {
    let row = rows.get(at).filter(|row| row.line != line)?;
    Some(RowEdit::Update(at, ChatCommandRow { line: line.into(), ..row.clone() }))
}

/// The commands whose keys in `shortcuts`, listed anew, aren't the ones shown: only their keys
/// change, so a line being typed in keeps its text and focus.
pub fn refresh_keys(rows: &[ChatCommandRow], shortcuts: &[ShortcutRow]) -> Vec<RowEdit<ChatCommandRow>> {
    rows.iter()
        .enumerate()
        .filter_map(|(at, row)| {
            let keys = keys_of(&row.id, shortcuts);
            (keys != row.keys).then(|| RowEdit::Update(at, ChatCommandRow { keys, ..row.clone() }))
        })
        .collect()
}

/// The commands as Save writes them into the config, before it gives the new ones their ids.
pub fn commands(rows: &[ChatCommandRow]) -> Vec<OwnCommand> {
    rows.iter().map(|row| OwnCommand { id: row.id.clone(), line: row.line.clone() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(id: &str, line: &str) -> OwnCommand {
        OwnCommand { id: id.into(), line: line.into() }
    }

    fn chat() -> ChatConfig {
        ChatConfig { commands: vec![saved("chat-1", "/afk"), saved("chat-3", "/dnd busy")], last_id: 3 }
    }

    fn row(id: &str, line: &str, keys: &str) -> ChatCommandRow {
        ChatCommandRow { id: id.into(), line: line.into(), keys: keys.into() }
    }

    /// The shortcut rows of `chat`'s commands, with `keys` by id.
    fn shortcuts(chat: &ChatConfig, keys: &[(&str, &str)]) -> Vec<ShortcutRow> {
        let keys_of = |id: &str| keys.iter().find(|(of, _)| *of == id).map(|(_, keys)| keys.to_string()).unwrap_or_default();
        ShortcutRow::list(&chat.commands, |shortcut| keys_of(&shortcut.id))
    }

    /// `rows` after `edits`, made the way the model makes them.
    fn edited(mut rows: Vec<ChatCommandRow>, edits: impl IntoIterator<Item = RowEdit<ChatCommandRow>>) -> Vec<ChatCommandRow> {
        for edit in edits {
            assert!(edit.fits(&rows), "{edit:?} fits {rows:?}");
            edit.apply(&mut rows);
        }
        rows
    }

    #[test]
    fn the_saved_commands_load_with_their_keys() {
        let chat = chat();
        let rows = ChatCommandRow::list(&chat, &shortcuts(&chat, &[("chat-3", "F7"), ("hideout", "F5")]));
        assert_eq!(rows, [row("chat-1", "/afk", ""), row("chat-3", "/dnd busy", "F7")]);
        assert_eq!(ChatCommandRow::list(&ChatConfig::default(), &[]), []);
    }

    #[test]
    fn commands_load_before_their_keys_are_listed() {
        // Settings loads the commands as it opens, before the desktop has listed the shortcuts.
        assert_eq!(ChatCommandRow::list(&chat(), &[]), [row("chat-1", "/afk", ""), row("chat-3", "/dnd busy", "")]);
    }

    #[test]
    fn a_new_command_goes_in_after_the_others_without_an_id() {
        let rows = ChatCommandRow::list(&chat(), &[]);
        let add = add(&rows);
        assert_eq!(add, RowEdit::Insert(2, row("", "", "")));
        assert_eq!(edited(rows, [add]).len(), 3);
        assert_eq!(super::add(&[]), RowEdit::Insert(0, ChatCommandRow::default()));
    }

    #[test]
    fn deleting_a_command_takes_out_its_row_alone() {
        let rows = ChatCommandRow::list(&chat(), &[]);
        let remove = remove(&rows, 0).unwrap();
        assert_eq!(remove, RowEdit::Remove(0));
        assert_eq!(edited(rows.clone(), [remove]), [row("chat-3", "/dnd busy", "")]);
        assert_eq!(super::remove(&rows, 2), None, "no such row");
    }

    #[test]
    fn typing_a_line_changes_that_row_alone() {
        let rows = edited(ChatCommandRow::list(&chat(), &[]), [add(&ChatCommandRow::list(&chat(), &[]))]);
        let typed = set_line(&rows, 2, "/oos").unwrap();
        assert_eq!(typed, RowEdit::Update(2, row("", "/oos", "")));
        let rows = edited(rows, [typed]);
        assert_eq!(set_line(&rows, 2, "/oos"), None, "the same line");
        assert_eq!(set_line(&rows, 3, "/oos"), None, "no such row");
        assert_eq!(set_line(&rows, 0, "/afk back in 5"), Some(RowEdit::Update(0, row("chat-1", "/afk back in 5", ""))));
    }

    #[test]
    fn listed_keys_update_only_the_commands_whose_keys_changed() {
        let chat = chat();
        let rows = ChatCommandRow::list(&chat, &shortcuts(&chat, &[("chat-1", "F6")]));
        let refresh = refresh_keys(&rows, &shortcuts(&chat, &[("chat-1", "F6"), ("chat-3", "F7")]));
        assert_eq!(refresh, [RowEdit::Update(1, row("chat-3", "/dnd busy", "F7"))]);
        assert_eq!(refresh_keys(&rows, &shortcuts(&chat, &[("chat-1", "F6")])), [], "nothing changed");
    }

    #[test]
    fn listed_keys_keep_the_lines_being_typed() {
        let chat = chat();
        let rows = ChatCommandRow::list(&chat, &[]);
        let rows = edited(rows.clone(), [add(&rows)]);
        let rows = edited(rows.clone(), set_line(&rows, 0, "/afk lunch"));
        let refresh = refresh_keys(&rows, &shortcuts(&chat, &[("chat-1", "F6")]));
        assert_eq!(refresh, [RowEdit::Update(0, row("chat-1", "/afk lunch", "F6"))], "a new command, with no id, has no keys");
    }

    #[test]
    fn save_writes_each_command_with_its_line_in_order() {
        let rows = ChatCommandRow::list(&chat(), &[]);
        let rows = edited(rows.clone(), [add(&rows)]);
        let rows = edited(rows.clone(), set_line(&rows, 2, "/oos"));
        let rows = edited(rows.clone(), remove(&rows, 0));
        assert_eq!(commands(&rows), [saved("chat-3", "/dnd busy"), saved("", "/oos")]);
        let mut saving = ChatConfig { commands: commands(&rows), last_id: 3 };
        saving.assign_ids();
        assert_eq!(saving.commands, [saved("chat-3", "/dnd busy"), saved("chat-4", "/oos")], "ids are never reused");
    }
}

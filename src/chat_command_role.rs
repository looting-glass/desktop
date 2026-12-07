//! What each part of an own chat command's row in *Settings → Shortcuts* reads from a
//! `ChatCommandRow`: the roles of the `ChatCommands` model (`chat_commands_model.rs`).

use crate::chat_command_row::ChatCommandRow;
use crate::list_model::RoleValue;
use crate::named_enum::named_enum;

/// A value of an own chat command's row that Settings shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatCommandRole {
    Id,
    Line,
    Keys,
}

// The names of the `required property`s the own commands' delegate binds to.
named_enum!(ChatCommandRole, "chat command role", {
    Id => "id",
    Line => "line",
    Keys => "keys",
});

impl ChatCommandRole {
    /// What `row` shows for this role.
    pub fn value(self, row: &ChatCommandRow) -> RoleValue<'_> {
        match self {
            ChatCommandRole::Id => RoleValue::Text(&row.id),
            ChatCommandRole::Line => RoleValue::Text(&row.line),
            ChatCommandRole::Keys => RoleValue::Text(&row.keys),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ChatConfig, OwnCommand};
    use crate::shortcut_list::ShortcutRow;

    #[test]
    fn each_role_reads_its_own_part_of_the_row() {
        let chat = ChatConfig { commands: vec![OwnCommand { id: "chat-2".into(), line: "/afk back in 5".into() }], last_id: 2 };
        let shortcuts = ShortcutRow::list(&chat.commands, |s| if s.id == "chat-2" { "F7".into() } else { String::new() });
        let rows = ChatCommandRow::list(&chat, &shortcuts);
        assert_eq!(
            ChatCommandRole::ALL.map(|role| role.value(&rows[0])),
            [RoleValue::Text("chat-2"), RoleValue::Text("/afk back in 5"), RoleValue::Text("F7")]
        );
    }
}

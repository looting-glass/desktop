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

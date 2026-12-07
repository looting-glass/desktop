//! What each part of a shortcut's row in *Settings → Shortcuts* reads from a `ShortcutRow`: the
//! roles of the `ShortcutRows` model (`shortcut_rows_model.rs`), decided here where `cargo test`
//! reaches them.

use crate::list_model::RoleValue;
use crate::named_enum::named_enum;
use crate::shortcut_list::ShortcutRow;

/// A value of a shortcut's row that Settings shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutRole {
    Id,
    Section,
    Description,
    Line,
    OnlyIn,
    InGame,
    Keys,
    Own,
}

// The names of the `required property`s the Shortcuts page's delegates bind to.
named_enum!(ShortcutRole, "shortcut role", {
    Id => "id",
    Section => "section",
    Description => "description",
    Line => "line",
    OnlyIn => "onlyIn",
    InGame => "inGame",
    Keys => "keys",
    Own => "own",
});

impl ShortcutRole {
    /// What `row` shows for this role.
    pub fn value(self, row: &ShortcutRow) -> RoleValue<'_> {
        match self {
            ShortcutRole::Id => RoleValue::Text(&row.id),
            ShortcutRole::Section => RoleValue::Text(row.section.name()),
            ShortcutRole::Description => RoleValue::Text(&row.description),
            ShortcutRole::Line => RoleValue::Text(&row.line),
            ShortcutRole::OnlyIn => RoleValue::Text(&row.only_in),
            ShortcutRole::InGame => RoleValue::Flag(row.in_game),
            ShortcutRole::Keys => RoleValue::Text(&row.keys),
            ShortcutRole::Own => RoleValue::Flag(row.own),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::OwnCommand;

    #[test]
    fn each_role_reads_its_own_part_of_the_row() {
        let own = [OwnCommand { id: "chat-1".into(), line: "/afk".into() }];
        let rows = ShortcutRow::list(&own, |s| if s.id == "kingsmarch" { "F6".into() } else { String::new() });
        let values = |id: &str| ShortcutRole::ALL.map(|role| role.value(rows.iter().find(|row| row.id == id).unwrap()));
        assert_eq!(
            values("kingsmarch"),
            [
                RoleValue::Text("kingsmarch"),
                RoleValue::Text("chat-commands"),
                RoleValue::Text("Go to Kingsmarch"),
                RoleValue::Text("/kingsmarch"),
                RoleValue::Text("PoE 1"),
                RoleValue::Flag(true),
                RoleValue::Text("F6"),
                RoleValue::Flag(false),
            ]
        );
        assert_eq!(
            values("settings"),
            [
                RoleValue::Text("settings"),
                RoleValue::Text("windows"),
                RoleValue::Text("Looting Glass settings"),
                RoleValue::Text(""),
                RoleValue::Text(""),
                RoleValue::Flag(false),
                RoleValue::Text(""),
                RoleValue::Flag(false),
            ]
        );
        assert_eq!(values("chat-1")[7], RoleValue::Flag(true), "the player's own command");
    }
}

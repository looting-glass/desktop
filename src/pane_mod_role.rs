//! What each mod line of the item pane reads from a `PaneMod`: the roles of the `PaneMods` model
//! (`pane_mods_model.rs`), decided here where `cargo test` reaches them.

use crate::item_pane::PaneMod;
use crate::list_model::RoleValue;
use crate::named_enum::named_enum;

/// A value of a mod line that the pane shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneModRole {
    Text,
    Kind,
    FirstOfKind,
    Rank,
    TopRank,
    Range,
    Matched,
    YourRoll,
}

// The names of the `required property`s the pane's mod delegate binds to.
named_enum!(PaneModRole, "pane mod role", {
    Text => "text",
    Kind => "kind",
    FirstOfKind => "firstOfKind",
    Rank => "rank",
    TopRank => "topRank",
    Range => "range",
    Matched => "matched",
    YourRoll => "yourRoll",
});

impl PaneModRole {
    /// What `line` shows for this role. The kind is its name ("explicit"), which the pane writes
    /// as the group's heading, as the filter rows write it as their tag.
    pub fn value(self, line: &PaneMod) -> RoleValue<'_> {
        match self {
            PaneModRole::Text => RoleValue::Text(&line.text),
            PaneModRole::Kind => RoleValue::Text(line.kind.name()),
            PaneModRole::FirstOfKind => RoleValue::Flag(line.first_of_kind),
            PaneModRole::Rank => RoleValue::Text(&line.rank),
            PaneModRole::TopRank => RoleValue::Flag(line.top_rank),
            PaneModRole::Range => RoleValue::Text(&line.range),
            PaneModRole::Matched => RoleValue::Flag(line.matched),
            PaneModRole::YourRoll => RoleValue::Text(&line.your_roll),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ModKind;

    #[test]
    fn each_role_reads_its_own_field() {
        let line = PaneMod {
            kind: ModKind::Fractured,
            first_of_kind: true,
            text: "15% increased Movement Speed".into(),
            rank: "P5".into(),
            top_rank: false,
            range: "15".into(),
            matched: true,
            your_roll: "15".into(),
        };
        assert_eq!(
            PaneModRole::ALL.map(|role| role.value(&line)),
            [
                RoleValue::Text("15% increased Movement Speed"),
                RoleValue::Text("fractured"),
                RoleValue::Flag(true),
                RoleValue::Text("P5"),
                RoleValue::Flag(false),
                RoleValue::Text("15"),
                RoleValue::Flag(true),
                RoleValue::Text("15"),
            ]
        );
    }
}

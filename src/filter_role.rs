//! What each part of a filter's row in the overlay reads from a `FilterRow`: the roles of the
//! `SearchFilters` model (`search_filters.rs`), decided here where `cargo test` reaches them.

use crate::filter_row::FilterRow;
use crate::list_model::RoleValue;
use crate::named_enum::named_enum;

/// A value of a filter's row that the overlay shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterRole {
    Id,
    Label,
    Tag,
    Enabled,
    Min,
    Max,
    Tier,
    Range,
    Section,
    FirstInSection,
    SectionDetail,
}

// The names the filter editor's delegate reads from its `model`.
named_enum!(FilterRole, "filter role", {
    Id => "id",
    Label => "label",
    Tag => "tag",
    Enabled => "enabled",
    Min => "min",
    Max => "max",
    Tier => "tier",
    Range => "range",
    Section => "section",
    FirstInSection => "firstInSection",
    SectionDetail => "sectionDetail",
});

impl FilterRole {
    /// What `row` shows for this role.
    pub fn value(self, row: &FilterRow) -> RoleValue<'_> {
        match self {
            FilterRole::Id => RoleValue::Text(&row.id),
            FilterRole::Label => RoleValue::Text(&row.label),
            FilterRole::Tag => RoleValue::Text(&row.tag),
            FilterRole::Enabled => RoleValue::Flag(row.enabled),
            FilterRole::Min => RoleValue::Text(&row.min),
            FilterRole::Max => RoleValue::Text(&row.max),
            FilterRole::Tier => RoleValue::Number(row.tier.into()),
            FilterRole::Range => RoleValue::Text(&row.range),
            FilterRole::Section => RoleValue::Text(row.section.title()),
            FilterRole::FirstInSection => RoleValue::Flag(row.first_in_section),
            FilterRole::SectionDetail => RoleValue::Text(&row.section_detail),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::trade::tests::spec_for;

    #[test]
    fn each_role_reads_its_own_part_of_the_row() {
        let rows = FilterRow::list(&spec_for(include_str!("../dev/sceptre-poe2.txt"), Game::Poe2).filters);
        assert_eq!(
            FilterRole::ALL.map(|role| role.value(&rows[3])),
            [
                RoleValue::Text("explicit.stat_mock18"),
                RoleValue::Text("Allies in your Presence deal 74% increased Damage"),
                RoleValue::Text("explicit"),
                RoleValue::Flag(true),
                RoleValue::Text("59"),
                RoleValue::Text("89"),
                RoleValue::Number(4),
                RoleValue::Text("65–74"),
                RoleValue::Text("Mods"),
                RoleValue::Flag(true),
                RoleValue::Text("4 of 6"),
            ]
        );
    }
}

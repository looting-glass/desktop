//! What each part of a filter's row in the overlay reads from a `FilterRow`: the roles of the
//! `SearchFilters` model (`search_filters.rs`), decided here where `cargo test` reaches them.

use crate::filter_row::FilterRow;
use crate::list_model::RoleValue;
use crate::named_enum::named_enum;

/// A value of a filter's row that the overlay shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterRole {
    Label,
    Tag,
    Tooltip,
    Enabled,
    HasMin,
    HasMax,
    Min,
    Max,
    Tier,
    Section,
    FirstInSection,
    SectionDetail,
}

// The names the filter editor's delegate reads from its `model`.
named_enum!(FilterRole, "filter role", {
    Label => "label",
    Tag => "tag",
    Tooltip => "tooltip",
    Enabled => "enabled",
    HasMin => "hasMin",
    HasMax => "hasMax",
    Min => "min",
    Max => "max",
    Tier => "tier",
    Section => "section",
    FirstInSection => "firstInSection",
    SectionDetail => "sectionDetail",
});

impl FilterRole {
    /// What `row` shows for this role.
    pub fn value(self, row: &FilterRow) -> RoleValue<'_> {
        match self {
            FilterRole::Label => RoleValue::Text(&row.label),
            FilterRole::Tag => RoleValue::Text(&row.tag),
            FilterRole::Tooltip => RoleValue::Text(&row.tooltip),
            FilterRole::Enabled => RoleValue::Flag(row.enabled),
            FilterRole::HasMin => RoleValue::Flag(row.comparison.has_min()),
            FilterRole::HasMax => RoleValue::Flag(row.comparison.has_max()),
            FilterRole::Min => RoleValue::Text(&row.min),
            FilterRole::Max => RoleValue::Text(&row.max),
            FilterRole::Tier => RoleValue::Number(row.tier.into()),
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
        let rows = FilterRow::list(&spec_for(include_str!("../dev/boots.txt"), Game::Poe1).filters);
        assert_eq!(
            FilterRole::ALL.map(|role| role.value(&rows[4])),
            [
                RoleValue::Text("+52 to maximum Life"),
                RoleValue::Text(""),
                RoleValue::Text("+52 to maximum Life"),
                RoleValue::Flag(false),
                RoleValue::Flag(true),
                RoleValue::Flag(true),
                RoleValue::Text("41"),
                RoleValue::Text("63"),
                RoleValue::Number(0),
                RoleValue::Text("Mods"),
                RoleValue::Flag(true),
                RoleValue::Text("1 of 5"),
            ]
        );
    }
}

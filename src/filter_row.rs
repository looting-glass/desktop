//! What the overlay's filter list shows for each filter of the spec: the rows of the
//! `SearchFilters` model (`search_filters.rs`), worked out here where `cargo test` reaches them.

use crate::trade::Filter;

/// The group a filter is listed in, under a header that folds it away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterSection {
    /// The item's properties, such as its armour or item level.
    Properties,
    /// Pseudo stats, the totals of the mods that add to the same stat.
    Totals,
    /// The item's own mods.
    Mods,
}

impl FilterSection {
    /// The section of a filter with `tag`.
    pub fn of(tag: &str) -> FilterSection {
        match tag {
            "pseudo" => FilterSection::Totals,
            "property" | "weapon" | "socket" | "influence" => FilterSection::Properties,
            _ => FilterSection::Mods,
        }
    }

    /// The header's title.
    pub fn title(self) -> &'static str {
        match self {
            FilterSection::Properties => "Properties",
            FilterSection::Totals => "Totals (pseudo stats)",
            FilterSection::Mods => "Mods",
        }
    }
}

/// One filter as its row shows it. Nothing is null, as the QML tests' stand-in, a `ListModel`,
/// can't hold a null role: a missing bound or range is empty text, a missing tier 0.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterRow {
    /// The filter's id as the spec stores it (`flag:fractured_item`), which says whether it has
    /// bounds at all.
    pub id: String,
    pub label: String,
    pub tag: String,
    pub enabled: bool,
    /// The min and max fields' text.
    pub min: String,
    pub max: String,
    /// The mod's tier from advanced item text; tiers count from 1.
    pub tier: u32,
    /// The mod's roll range from advanced item text ("50–59").
    pub range: String,
    pub section: FilterSection,
    /// The row opens its section, so it draws the section's header.
    pub first_in_section: bool,
    /// On the row that opens a section, the header's count of the section's filters that are on
    /// ("2 of 6"); empty on the others, so an edit changes only its own row and the header's.
    pub section_detail: String,
}

impl FilterRow {
    /// The rows of `filters`, in their order.
    pub fn list(filters: &[Filter]) -> Vec<FilterRow> {
        let sections: Vec<_> = filters.iter().map(|filter| FilterSection::of(&filter.tag)).collect();
        filters
            .iter()
            .zip(&sections)
            .enumerate()
            .map(|(row, (filter, &section))| {
                let first_in_section = row == 0 || sections[row - 1] != section;
                FilterRow {
                    id: filter.id.to_string(),
                    label: filter.label.clone(),
                    tag: filter.tag.clone(),
                    enabled: filter.enabled,
                    min: bound_text(filter.min),
                    max: bound_text(filter.max),
                    tier: filter.tier.unwrap_or(0),
                    range: filter.range.clone().unwrap_or_default(),
                    section,
                    first_in_section,
                    section_detail: if first_in_section { section_detail(filters, &sections, section) } else { String::new() },
                }
            })
            .collect()
    }
}

/// How many of `rows` are on.
pub fn enabled_count(rows: &[FilterRow]) -> usize {
    rows.iter().filter(|row| row.enabled).count()
}

/// A bound as its field shows it: the number as typed (46, not 46.0), or nothing.
fn bound_text(bound: Option<f64>) -> String {
    bound.map(|value| value.to_string()).unwrap_or_default()
}

/// "2 of 6": how many of the filters in `section` are on, of how many. `sections` holds each
/// filter's section.
fn section_detail(filters: &[Filter], sections: &[FilterSection], section: FilterSection) -> String {
    let in_section = || filters.iter().zip(sections).filter(move |&(_, &of)| of == section).map(|(filter, _)| filter);
    let enabled = in_section().filter(|filter| filter.enabled).count();
    format!("{enabled} of {}", in_section().count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;
    use crate::edited_spec::{Bound, EditedSpec};
    use crate::list_model::RowsChange;
    use crate::trade::tests::spec_for;

    fn boots() -> EditedSpec {
        EditedSpec::new(spec_for(include_str!("../dev/boots.txt"), Game::Poe1))
    }

    fn rows(spec: &EditedSpec) -> Vec<FilterRow> {
        FilterRow::list(&spec.spec().filters)
    }

    /// Each row's section, whether it opens it, and its header's count.
    fn sections(rows: &[FilterRow]) -> Vec<(FilterSection, bool, &str)> {
        rows.iter().map(|row| (row.section, row.first_in_section, row.section_detail.as_str())).collect()
    }

    #[test]
    fn a_row_shows_its_filter() {
        let rows = rows(&boots());
        assert_eq!(
            rows[3],
            FilterRow {
                id: "pseudo.pseudo_total_life".into(),
                label: "+52 total maximum Life".into(),
                tag: "pseudo".into(),
                enabled: true,
                min: "41".into(),
                max: "63".into(),
                tier: 0,
                range: String::new(),
                section: FilterSection::Totals,
                first_in_section: false,
                section_detail: String::new(),
            }
        );
        assert_eq!((rows[0].id.as_str(), rows[0].min.as_str(), rows[0].max.as_str()), ("prop:ev", "312", ""), "no max");
    }

    #[test]
    fn advanced_item_text_shows_tiers_and_roll_ranges() {
        let rows = FilterRow::list(&spec_for(include_str!("../dev/sceptre-poe2.txt"), Game::Poe2).filters);
        let tiers: Vec<_> = rows.iter().map(|row| (row.tier, row.range.as_str())).collect();
        assert_eq!(
            tiers,
            [(0, ""), (0, ""), (0, ""), (0, ""), (4, "65–74"), (11, "10–14"), (5, "39–44"), (1, "66–80"), (4, "5–7"), (1, "")]
        );
    }

    #[test]
    fn rows_are_grouped_into_properties_totals_and_mods_with_a_count_on_each_header() {
        use FilterSection::*;
        assert_eq!(
            sections(&rows(&boots())),
            [
                (Properties, true, "0 of 2"),
                (Properties, false, ""),
                (Totals, true, "2 of 2"),
                (Totals, false, ""),
                (Mods, true, "1 of 5"),
                (Mods, false, ""),
                (Mods, false, ""),
                (Mods, false, ""),
                (Mods, false, ""),
            ]
        );
        let ring = FilterRow::list(&spec_for(include_str!("../dev/ring-poe2.txt"), Game::Poe2).filters);
        assert_eq!(
            sections(&ring),
            [
                (Properties, true, "0 of 1"),
                (Totals, true, "2 of 3"),
                (Totals, false, ""),
                (Totals, false, ""),
                (Mods, true, "0 of 6"),
                (Mods, false, ""),
                (Mods, false, ""),
                (Mods, false, ""),
                (Mods, false, ""),
                (Mods, false, ""),
            ]
        );
    }

    #[test]
    fn each_tag_has_its_section() {
        use FilterSection::*;
        let tags = ["property", "weapon", "socket", "influence", "pseudo", "explicit", "implicit", "desecrated", "enchant"];
        assert_eq!(tags.map(FilterSection::of), [Properties, Properties, Properties, Properties, Totals, Mods, Mods, Mods, Mods]);
        assert_eq!([Properties, Totals, Mods].map(FilterSection::title), ["Properties", "Totals (pseudo stats)", "Mods"]);
    }

    #[test]
    fn the_counts_are_of_the_filters_on_and_of_all() {
        let ring = FilterRow::list(&spec_for(include_str!("../dev/ring-poe2.txt"), Game::Poe2).filters);
        assert_eq!((enabled_count(&ring), ring.len()), (2, 10));
        assert_eq!(enabled_count(&[]), 0);
    }

    #[test]
    fn a_toggled_filter_changes_its_row_and_its_sections_header() {
        let mut spec = boots();
        let before = rows(&spec);
        spec.toggle_filter(6);
        let after = rows(&spec);
        assert_eq!(RowsChange::between(&before, &after), Some(RowsChange::Edited(4..=6)));
        assert_eq!((after[4].section_detail.as_str(), after[6].enabled), ("2 of 5", true));
    }

    #[test]
    fn the_header_row_toggled_changes_only_itself() {
        let mut spec = boots();
        let before = rows(&spec);
        spec.toggle_filter(2);
        assert_eq!(RowsChange::between(&before, &rows(&spec)), Some(RowsChange::Edited(2..=2)));
    }

    #[test]
    fn a_bound_that_changes_nothing_changes_no_rows() {
        let mut spec = boots();
        let before = rows(&spec);
        spec.set_bound(4, Bound::Min, 41.0);
        assert_eq!(RowsChange::between(&before, &rows(&spec)), None);
    }

    #[test]
    fn a_new_bound_changes_its_row_and_the_header_of_the_filter_it_turns_on() {
        let mut spec = boots();
        let before = rows(&spec);
        spec.set_bound(8, Bound::Max, 20.0);
        let after = rows(&spec);
        assert_eq!(RowsChange::between(&before, &after), Some(RowsChange::Edited(4..=8)));
        assert_eq!((after[8].max.as_str(), after[8].enabled), ("20", true));
    }

    #[test]
    fn a_new_items_filters_replace_the_rows() {
        // A new item starts with no spec, and its filters come once they're made.
        assert_eq!(RowsChange::between(&[], &rows(&boots())), Some(RowsChange::Replaced));
    }
}

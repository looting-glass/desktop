//! What the overlay's list models (`SearchFilters`, `Listings`, `PaneMods`) were last sent, and
//! what a change to the view sends them. A change is checked against what was sent, so the many
//! changes that touch no list (a poe.ninja price, the state) send nothing and copy no listings.

use crate::check::Ticket;
use crate::filter_row::FilterRow;
use crate::item_pane::PaneMod;
use crate::overlay_view::OverlayView;
use crate::trade::Listing;

/// The lists as the models were last sent them, and the check they're for.
#[derive(Debug, Default)]
pub struct SentLists {
    check: Option<Ticket>,
    filter_rows: Vec<FilterRow>,
    listings: Vec<Listing>,
    pane_mods: Vec<PaneMod>,
}

/// What a change to the view sends the list models; none for a list that didn't change.
#[derive(Debug, PartialEq)]
pub struct ListsChange {
    pub filter_rows: Option<FilterRowsChange>,
    pub listings: Option<Vec<Listing>>,
    /// The open listing's mod lines, or none where they didn't change; empty once the pane closes.
    pub pane_mods: Option<Vec<PaneMod>>,
}

/// How the filters' model shows its new rows.
#[derive(Debug, PartialEq)]
pub enum FilterRowsChange {
    /// A new item's rows, in place of the ones before.
    Replace(Vec<FilterRow>),
    /// The same item's rows after an edit, changed in place, so the delegates and the focus in
    /// them stay.
    Update(Vec<FilterRow>),
}

impl SentLists {
    /// What `view`, just changed, sends the models, kept as what they show from now on.
    pub fn send(&mut self, view: &OverlayView) -> ListsChange {
        let rows = view.filter_rows();
        let filter_rows = if view.check != self.check {
            Some(FilterRowsChange::Replace(rows.clone()))
        } else if rows != self.filter_rows {
            Some(FilterRowsChange::Update(rows.clone()))
        } else {
            None
        };
        self.check = view.check;
        self.filter_rows = rows;
        let listings = (view.listings != self.listings).then(|| view.listings.clone());
        if let Some(listings) = &listings {
            self.listings.clone_from(listings);
        }
        // The open listing's lines change with it, with the listings, and with the filters they're
        // marked against.
        let lines = view.pane_mods();
        let pane_mods = (lines != self.pane_mods).then(|| lines.clone());
        self.pane_mods = lines;
        ListsChange { filter_rows, listings, pane_mods }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::Current;
    use crate::config::Game;
    use crate::edited_spec::EditedSpec;
    use crate::mock::fetched_items;
    use crate::trade::tests::spec_for;
    use crate::trade::{FilterId, ListedItem};

    /// A new item's view, with its filters made.
    fn checked(check: Ticket) -> OverlayView {
        OverlayView {
            check: Some(check),
            spec: Some(EditedSpec::new(spec_for(include_str!("../dev/boots.txt"), Game::Poe1))),
            ..OverlayView::checking("Slink Boots".into(), None)
        }
    }

    fn listing(price: &str) -> Listing {
        Listing { price: price.into(), seller: "Seller".into(), age: "3h".into(), item: Default::default(), stale: false, asking: None }
    }

    #[test]
    fn a_new_items_filters_replace_the_rows() {
        let mut sent = SentLists::default();
        let view = checked(Current::default().new_item());
        let change = sent.send(&view);
        let Some(FilterRowsChange::Replace(rows)) = change.filter_rows else { panic!("{:?}", change.filter_rows) };
        let filters = &view.spec.as_ref().unwrap().spec().filters;
        assert_eq!(rows.iter().map(|row| &row.label).collect::<Vec<_>>(), filters.iter().map(|f| &f.label).collect::<Vec<_>>());
        assert_eq!(change.listings, None, "no listings yet, and none were shown");
    }

    #[test]
    fn an_edit_updates_the_rows_in_place() {
        let mut sent = SentLists::default();
        let mut view = checked(Current::default().new_item());
        sent.send(&view);
        view.spec.as_mut().unwrap().toggle_filter(6);
        let Some(FilterRowsChange::Update(rows)) = sent.send(&view).filter_rows else { panic!("not an update") };
        assert!(rows[6].enabled, "the toggled filter is on");
    }

    #[test]
    fn the_next_item_replaces_the_rows_even_when_they_read_the_same() {
        let mut current = Current::default();
        let mut sent = SentLists::default();
        let rows = |change: ListsChange| match change.filter_rows {
            Some(FilterRowsChange::Replace(rows)) => rows,
            other => panic!("not a replacement: {other:?}"),
        };
        let first = rows(sent.send(&checked(current.new_item())));
        assert_eq!(rows(sent.send(&checked(current.new_item()))), first);
    }

    #[test]
    fn a_change_to_anything_else_sends_nothing() {
        let mut sent = SentLists::default();
        let mut view = checked(Current::default().new_item());
        view.listings = vec![listing("12 chaos")];
        sent.send(&view);
        view.ninja = "12 chaos".into();
        assert_eq!(sent.send(&view), ListsChange { filter_rows: None, listings: None, pane_mods: None });
    }

    #[test]
    fn new_listings_are_sent_once() {
        let mut sent = SentLists::default();
        let mut view = checked(Current::default().new_item());
        sent.send(&view);
        view.found(vec![listing("12 chaos"), listing("14 chaos")], 2, "https://trade/abc".into());
        assert_eq!(sent.send(&view).listings, Some(vec![listing("12 chaos"), listing("14 chaos")]));
        assert_eq!(sent.send(&view).listings, None);
        view.listings.clear();
        assert_eq!(sent.send(&view).listings, Some(Vec::new()), "none, as for the next item");
    }

    #[test]
    fn an_open_listings_mod_lines_are_sent_once() {
        let mut sent = SentLists::default();
        let mut view = checked(Current::default().new_item());
        let mut boots = listing("12 chaos");
        boots.item = crate::trade::ListedItem::from_fetch(
            &serde_json::json!({ "explicitMods": ["+52 to maximum Life"] }),
            crate::config::Game::Poe1,
        );
        view.found(vec![boots], 1, "https://trade/abc".into());
        assert_eq!(sent.send(&view).pane_mods, None, "no listing open");
        view.click_listing(0);
        let lines = sent.send(&view).pane_mods.expect("the open listing's lines");
        assert_eq!(lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["+52 to maximum Life"]);
        assert_eq!(sent.send(&view).pane_mods, None);
        view.close_listing();
        assert_eq!(sent.send(&view).pane_mods, Some(Vec::new()), "the pane closed");
    }

    #[test]
    fn the_open_listings_lines_are_sent_again_when_a_filter_they_match_is_toggled() {
        let mut sent = SentLists::default();
        let mut view = checked(Current::default().new_item());
        let mut boots = listing("12 chaos");
        boots.item = ListedItem::from_fetch(&fetched_items(Game::Poe1)[0], Game::Poe1);
        view.found(vec![boots], 1, "https://trade/abc".into());
        view.click_listing(0);
        let before = sent.send(&view).pane_mods.expect("opened");
        // Both pairs of boots have 25% increased Movement Speed, which the search starts with.
        let spec = view.spec.as_mut().unwrap();
        let speed = FilterId::Stat("explicit.stat_2250533757".into());
        let row = spec.spec().filters.iter().position(|f| f.id == speed).expect("a movement speed filter");
        spec.toggle_filter(row);
        let after = sent.send(&view).pane_mods.expect("sent again without the filter's mark");
        let marked = |lines: &[PaneMod]| lines.iter().any(|l| l.matched && l.text == "25% increased Movement Speed");
        assert_eq!((marked(&before), marked(&after)), (true, false));
    }
}

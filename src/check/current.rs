//! Which price check the overlay is showing: the item, its latest search and its latest map check
//! view. Every result is for one of them, its `Ticket`, and is shown only while that is still the
//! latest: a check's results can arrive after the next check has started (each key press runs on
//! a task of its own, and the first check of a run waits for the trade data), and they'd land on
//! the newer item.

/// What a result is for: an item, or one of its searches or map check views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    item: u64,
    part: Option<Part>,
}

impl Ticket {
    /// The item this is for, or part of.
    pub fn item(self) -> Ticket {
        Ticket { item: self.item, part: None }
    }

    /// A number for the item this is for, or part of, which changes from one item to the next.
    /// Cut to 32 bits for QML, where it still changes with every item.
    pub fn number(self) -> i32 {
        self.item as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Search(u64),
    MapView(u64),
}

#[derive(Debug, Default)]
pub struct Current {
    item: u64,
    search: u64,
    map_view: u64,
}

impl Current {
    /// A new item: what was started for the one before is no longer wanted.
    pub fn new_item(&mut self) -> Ticket {
        self.item += 1;
        Ticket { item: self.item, part: None }
    }

    /// A new search for `item`, replacing its last one; none when a newer item has started.
    pub fn new_search(&mut self, item: Ticket) -> Option<Ticket> {
        self.is_latest(item).then(|| {
            self.search += 1;
            Ticket { item: self.item, part: Some(Part::Search(self.search)) }
        })
    }

    /// A new map check view for `item` (its marks changed), replacing its last one; none when a
    /// newer item has started.
    pub fn new_map_view(&mut self, item: Ticket) -> Option<Ticket> {
        self.is_latest(item).then(|| {
            self.map_view += 1;
            Ticket { item: self.item, part: Some(Part::MapView(self.map_view)) }
        })
    }

    fn is_latest(&self, ticket: Ticket) -> bool {
        ticket.item == self.item
    }

    /// Whether a result for `ticket` is for the latest of what it's part of.
    pub fn admits(&self, ticket: Ticket) -> bool {
        self.is_latest(ticket)
            && match ticket.part {
                None => true,
                Some(Part::Search(n)) => n == self.search,
                Some(Part::MapView(n)) => n == self.map_view,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_item_drops_everything_for_the_one_before() {
        let mut current = Current::default();
        let first = current.new_item();
        let search = current.new_search(first).unwrap();
        let map_view = current.new_map_view(first).unwrap();
        assert!(current.admits(first) && current.admits(search) && current.admits(map_view));
        current.new_item();
        assert!(!current.admits(first), "a late market price");
        assert!(!current.admits(search), "a slow search's listings");
        assert!(!current.admits(map_view), "a stash search for the map before");
    }

    #[test]
    fn a_new_search_drops_the_last_search_but_keeps_the_items_prices() {
        let mut current = Current::default();
        let item = current.new_item();
        let first = current.new_search(item).unwrap();
        let second = current.new_search(item).unwrap();
        assert!(!current.admits(first), "the filters before");
        assert!(current.admits(second));
        assert!(current.admits(item), "poe.ninja and the bulk exchange are for the item, not its filters");
    }

    #[test]
    fn an_item_no_longer_shown_starts_no_search() {
        let mut current = Current::default();
        let first = current.new_item();
        let second = current.new_item();
        let search = current.new_search(second).unwrap();
        assert_eq!(current.new_search(first), None, "it would replace the search for the item shown");
        assert_eq!(current.new_map_view(first), None);
        assert!(current.admits(search));
    }

    #[test]
    fn map_views_and_searches_go_their_own_ways() {
        let mut current = Current::default();
        let item = current.new_item();
        let search = current.new_search(item).unwrap();
        let first_view = current.new_map_view(item).unwrap();
        let second_view = current.new_map_view(item).unwrap();
        assert!(!current.admits(first_view), "built for the marks before");
        assert!(current.admits(second_view) && current.admits(search));
    }

    #[test]
    fn a_map_view_is_part_of_its_item() {
        let mut current = Current::default();
        let item = current.new_item();
        let view = current.new_map_view(item).unwrap();
        assert_eq!(view.item(), item);
        assert!(current.new_map_view(view.item()).is_some(), "a mark shows the map again");
    }
}

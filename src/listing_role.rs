//! What each column of the overlay's listings table reads from a `Listing`: the roles of the
//! `Listings` model (`listings_model.rs`), decided here where `cargo test` reaches them.

use crate::list_model::RoleValue;
use crate::named_enum::named_enum;
use crate::trade::Listing;

/// A value of a listing that the table shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingRole {
    Price,
    Seller,
    Age,
    Ilvl,
    Corrupted,
    Stale,
}

// The names of the `required property`s the listings table's delegate binds to.
named_enum!(ListingRole, "listing role", {
    Price => "price",
    Seller => "seller",
    Age => "age",
    Ilvl => "ilvl",
    Corrupted => "corrupted",
    Stale => "stale",
});

impl ListingRole {
    /// What `listing` shows for this role: "—" for a price the seller didn't set. An item level
    /// reads 0 when there's none, as the table shows "—" for it: the QML tests' stand-in, a
    /// `ListModel`, can't hold a null role.
    pub fn value(self, listing: &Listing) -> RoleValue<'_> {
        match self {
            ListingRole::Price if listing.price.is_empty() => RoleValue::Text("—"),
            ListingRole::Price => RoleValue::Text(&listing.price),
            ListingRole::Seller => RoleValue::Text(&listing.seller),
            ListingRole::Age => RoleValue::Text(&listing.age),
            ListingRole::Ilvl => RoleValue::Number(listing.item.item_level.unwrap_or(0)),
            ListingRole::Corrupted => RoleValue::Flag(listing.item.corrupted),
            ListingRole::Stale => RoleValue::Flag(listing.stale),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade::ListedItem;

    fn listing() -> Listing {
        Listing {
            price: "12 chaos".into(),
            seller: "Seller".into(),
            age: "3h".into(),
            item: ListedItem { item_level: Some(81), corrupted: true, ..ListedItem::default() },
            stale: false,
            asking: None,
        }
    }

    #[test]
    fn each_role_reads_its_own_field() {
        let listing = listing();
        assert_eq!(
            ListingRole::ALL.map(|role| role.value(&listing)),
            [
                RoleValue::Text("12 chaos"),
                RoleValue::Text("Seller"),
                RoleValue::Text("3h"),
                RoleValue::Number(81),
                RoleValue::Flag(true),
                RoleValue::Flag(false),
            ]
        );
    }

    #[test]
    fn a_listing_without_a_price_reads_a_dash() {
        let listing = Listing { price: String::new(), ..listing() };
        assert_eq!(ListingRole::Price.value(&listing), RoleValue::Text("—"));
    }

    #[test]
    fn no_item_level_reads_zero() {
        let listing = Listing { item: ListedItem::default(), ..listing() };
        assert_eq!(ListingRole::Ilvl.value(&listing), RoleValue::Number(0));
    }

    #[test]
    fn a_stale_listing_says_so() {
        let listing = Listing { stale: true, ..listing() };
        assert_eq!(ListingRole::Stale.value(&listing), RoleValue::Flag(true));
    }
}

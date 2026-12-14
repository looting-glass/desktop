//! What each row of the item picker's results reads from an `Item` it found: the roles of the
//! `ItemSearch` model (`item_search_model.rs`), decided here where `cargo test` reaches them.

use crate::list_model::RoleValue;
use crate::market::Item;
use crate::named_enum::named_enum;

/// A value of an item the picker found that a result row shows or picks with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSearchRole {
    ItemId,
    Name,
    Icon,
    Price,
    Change,
}

// The names the picker's delegate reads its row by (`model.name`, …). The id is `itemId`, as
// `id` is QML's own.
named_enum!(ItemSearchRole, "item search role", {
    ItemId => "itemId",
    Name => "name",
    Icon => "icon",
    Price => "price",
    Change => "change",
});

impl ItemSearchRole {
    /// What `item` shows for this role.
    pub fn value(self, item: &Item) -> RoleValue<'_> {
        match self {
            ItemSearchRole::ItemId => RoleValue::Text(&item.id),
            ItemSearchRole::Name => RoleValue::Text(&item.name),
            ItemSearchRole::Icon => RoleValue::Text(&item.icon),
            ItemSearchRole::Price => RoleValue::Text(&item.price),
            ItemSearchRole::Change => RoleValue::Text(&item.change),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_reads_its_own_field() {
        let item = Item {
            id: "divine".into(),
            name: "Divine Orb".into(),
            icon: "divine.png".into(),
            price: "180 chaos".into(),
            change: "+3%".into(),
            ..Item::default()
        };
        assert_eq!(
            ItemSearchRole::ALL.map(|role| role.value(&item)),
            [
                RoleValue::Text("divine"),
                RoleValue::Text("Divine Orb"),
                RoleValue::Text("divine.png"),
                RoleValue::Text("180 chaos"),
                RoleValue::Text("+3%"),
            ]
        );
    }
}

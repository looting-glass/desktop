//! What each part of a pinned trade's row in the currency window's sidebar reads from a
//! `PinnedTrade`: the roles of the `PinnedTrades` model (`pinned_trades_model.rs`). Each item's
//! values are roles of their own, plain values the delegate's `required property`s take, rather
//! than the item as one object (which the QML tests' stand-in, a `ListModel`, would also turn into
//! a model of its own).

use crate::list_model::RoleValue;
use crate::market::pins::PinnedTrade;
use crate::named_enum::named_enum;

/// A value of a pinned trade that the sidebar shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinnedTradeRole {
    HaveId,
    HaveName,
    HaveIcon,
    WantId,
    WantName,
    WantIcon,
}

// The names of the `required property`s the sidebar's delegate binds to.
named_enum!(PinnedTradeRole, "pinned trade role", {
    HaveId => "haveId",
    HaveName => "haveName",
    HaveIcon => "haveIcon",
    WantId => "wantId",
    WantName => "wantName",
    WantIcon => "wantIcon",
});

impl PinnedTradeRole {
    /// What `trade` shows for this role.
    pub fn value(self, trade: &PinnedTrade) -> RoleValue<'_> {
        match self {
            PinnedTradeRole::HaveId => RoleValue::Text(&trade.have.id),
            PinnedTradeRole::HaveName => RoleValue::Text(&trade.have.name),
            PinnedTradeRole::HaveIcon => RoleValue::Text(&trade.have.icon),
            PinnedTradeRole::WantId => RoleValue::Text(&trade.want.id),
            PinnedTradeRole::WantName => RoleValue::Text(&trade.want.name),
            PinnedTradeRole::WantIcon => RoleValue::Text(&trade.want.icon),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::Item;

    #[test]
    fn each_role_reads_its_own_part_of_the_trade() {
        let item = |id: &str, name: &str, icon: &str| Item { id: id.into(), name: name.into(), icon: icon.into(), ..Item::default() };
        let trade = PinnedTrade { have: item("ex", "Exalted Orb", "ex.png"), want: item("div", "Divine Orb", "") };
        assert_eq!(
            PinnedTradeRole::ALL.map(|role| role.value(&trade)),
            [
                RoleValue::Text("ex"),
                RoleValue::Text("Exalted Orb"),
                RoleValue::Text("ex.png"),
                RoleValue::Text("div"),
                RoleValue::Text("Divine Orb"),
                RoleValue::Text(""),
            ]
        );
    }
}

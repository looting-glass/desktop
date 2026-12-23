//! The type a search names. The trade site lists most items under their own base type, but some
//! under another's, told apart by a discriminator: a transfigured gem, "Bladefall of Trarthus", is
//! the type "Bladefall" with the discriminator "alt_z".

use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct ItemType {
    /// The type as the game names it: "Bladefall of Trarthus".
    pub name: String,
    /// Where the trade site lists it under another type.
    listed_as: Option<ListedAs>,
}

/// The type an item is listed under, and what tells it apart from the others there.
#[derive(Debug, Clone, PartialEq)]
struct ListedAs {
    /// "Bladefall".
    under: String,
    /// "alt_z".
    discriminator: String,
}

impl ItemType {
    /// A type the trade site lists under its own name.
    pub fn named(name: impl Into<String>) -> Self {
        ItemType { name: name.into(), listed_as: None }
    }

    /// A type the trade site lists under the type `under`, told apart by `discriminator`.
    pub fn listed_as(name: impl Into<String>, under: impl Into<String>, discriminator: impl Into<String>) -> Self {
        ItemType { name: name.into(), listed_as: Some(ListedAs { under: under.into(), discriminator: discriminator.into() }) }
    }

    /// The query's `type`: the name, or the type it's listed under with its discriminator, as the
    /// trade site's own searches send it.
    pub fn query(&self) -> Value {
        match &self.listed_as {
            None => json!(self.name),
            Some(ListedAs { under, discriminator }) => json!({ "option": under, "discriminator": discriminator }),
        }
    }
}

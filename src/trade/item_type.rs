//! The type a search names. The trade site lists most items under their own base type, but some
//! under another's, told apart by a discriminator: a transfigured gem, "Bladefall of Trarthus", is
//! the type "Bladefall" with the discriminator "alt_z".

use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct ItemType {
    /// The type as the game names it: "Bladefall of Trarthus".
    pub text: String,
    /// Where the trade site lists it under another type.
    listed_as: Option<ListedAs>,
}

/// The type an item is listed under, and what tells it apart from the others there.
#[derive(Debug, Clone, PartialEq)]
struct ListedAs {
    /// "Bladefall".
    base: String,
    /// "alt_z".
    discriminator: String,
}

impl ItemType {
    /// A type the trade site lists under its own name.
    pub fn named(text: impl Into<String>) -> Self {
        ItemType { text: text.into(), listed_as: None }
    }

    /// A type the trade site lists as the base type `base`, told apart by `discriminator`.
    pub fn listed_as(text: impl Into<String>, base: impl Into<String>, discriminator: impl Into<String>) -> Self {
        ItemType { text: text.into(), listed_as: Some(ListedAs { base: base.into(), discriminator: discriminator.into() }) }
    }

    /// The query's `type`: the name, or the base type with its discriminator, as the trade site's
    /// own searches send it.
    pub fn query(&self) -> Value {
        match &self.listed_as {
            None => json!(self.text),
            Some(ListedAs { base, discriminator }) => json!({ "option": base, "discriminator": discriminator }),
        }
    }
}

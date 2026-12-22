//! The type a search names. The trade site lists most items under their own base type, but some
//! under another's, told apart by a discriminator: a transfigured gem, "Bladefall of Trarthus", is
//! the type "Bladefall" with the discriminator "alt_z".

use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct ItemType {
    /// The type as the game names it: "Bladefall of Trarthus".
    pub text: String,
    /// The type it's listed under and its discriminator, where that isn't `text`.
    listed_as: Option<(String, String)>,
}

impl ItemType {
    /// A type the trade site lists under its own name.
    pub fn named(text: impl Into<String>) -> Self {
        ItemType { text: text.into(), listed_as: None }
    }

    /// A type the trade site lists as `kind`, told apart from it by `discriminator`.
    pub fn listed_as(text: impl Into<String>, kind: impl Into<String>, discriminator: impl Into<String>) -> Self {
        ItemType { text: text.into(), listed_as: Some((kind.into(), discriminator.into())) }
    }

    /// The query's `type`: the name, or the listed type with its discriminator.
    pub fn query(&self) -> Value {
        match &self.listed_as {
            None => json!(self.text),
            Some((kind, discriminator)) => json!({ "option": kind, "discriminator": discriminator }),
        }
    }
}

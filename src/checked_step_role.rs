//! What each part of a checked route's step in the currency window reads from a `CheckedStep`: the
//! roles of the `CheckedRoute` model (`checked_route_model.rs`).

use crate::list_model::RoleValue;
use crate::market::CheckedStep;
use crate::named_enum::named_enum;

/// A value of a checked step that the window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedStepRole {
    Text,
    Url,
}

// The names of the `required property`s the checked route's delegate binds to.
named_enum!(CheckedStepRole, "checked step role", {
    Text => "text",
    Url => "url",
});

impl CheckedStepRole {
    /// What `step` shows for this role.
    pub fn value(self, step: &CheckedStep) -> RoleValue<'_> {
        match self {
            CheckedStepRole::Text => RoleValue::Text(&step.text),
            CheckedStepRole::Url => RoleValue::Text(&step.url),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_reads_its_own_field() {
        let step =
            CheckedStep { text: "300 Exalted Orb → 16.7 Chaos Orb (18 exalted for 1, stock 400)".into(), url: "https://trade/x".into() };
        assert_eq!(
            CheckedStepRole::ALL.map(|role| role.value(&step)),
            [RoleValue::Text("300 Exalted Orb → 16.7 Chaos Orb (18 exalted for 1, stock 400)"), RoleValue::Text("https://trade/x")]
        );
    }

    #[test]
    fn a_step_without_a_search_has_no_url() {
        let step = CheckedStep {
            text: "Chaos Orb → Tabula Rasa: the trade site's exchange doesn't list Tabula Rasa".into(),
            url: String::new(),
        };
        assert_eq!(CheckedStepRole::Url.value(&step), RoleValue::Text(""));
    }
}

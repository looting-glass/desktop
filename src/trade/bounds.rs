//! The range a filter searches, and which of its ends the player can edit.

use super::Comparison;

/// The range a filter searches, either end open, and how its row compares: which of the two
/// bounds it offers to edit, whatever they start at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bounds {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub comparison: Comparison,
}

impl Bounds {
    /// Open at both ends: a yes/no filter.
    pub const ANY: Bounds = Bounds { min: None, max: None, comparison: Comparison::Presence };

    pub fn at_least(min: f64) -> Bounds {
        Bounds { min: Some(min), max: None, comparison: Comparison::AtLeast }
    }

    pub fn exactly(value: f64) -> Bounds {
        Bounds::between(Some(value), Some(value))
    }

    /// A minimum and a maximum to edit, either of which may start open.
    pub fn between(min: Option<f64>, max: Option<f64>) -> Bounds {
        Bounds { min, max, comparison: Comparison::Range }
    }
}

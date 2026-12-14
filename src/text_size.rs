//! The text size chosen in Settings → Appearance: a step up or down from the desktop's font, for
//! every window. QML multiplies the desktop's font by its scale (`Backend.textScale`, read in
//! `qml/textScale.js`), so a new size applies at once, without a restart.

use crate::named_enum::named_enum;
use serde::{Deserialize, Serialize};

/// The text size, written in the config by its name (`text_size = "large"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub enum TextSize {
    Small,
    /// The desktop's own font, which the layouts were drawn for.
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

named_enum!(TextSize, "text size", { Small => "small", Medium => "medium", Large => "large", ExtraLarge => "extra-large" });

impl TextSize {
    /// The desktop's font is multiplied by this. Windows' 9-point default comes out at about 10
    /// points with Large, the size the layouts were drawn at.
    pub fn scale(self) -> f64 {
        match self {
            Self::Small => 0.9,
            Self::Medium => 1.0,
            Self::Large => 1.15,
            Self::ExtraLarge => 1.3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_size_is_a_step_from_the_desktops_font() {
        let scales = TextSize::ALL.map(TextSize::scale);
        assert_eq!(scales, [0.9, 1.0, 1.15, 1.3], "small, medium, large, extra large");
    }

    #[test]
    fn medium_is_the_desktops_own_font() {
        assert_eq!(TextSize::default(), TextSize::Medium);
        assert_eq!(TextSize::Medium.scale(), 1.0);
    }

    #[test]
    fn goes_by_its_name_in_the_config() {
        for (size, name) in [(TextSize::Small, "\"small\""), (TextSize::ExtraLarge, "\"extra-large\"")] {
            assert_eq!(serde_json::to_string(&size).unwrap(), name);
            assert_eq!(serde_json::from_str::<TextSize>(name).unwrap(), size);
        }
        assert!(serde_json::from_str::<TextSize>("\"XL\"").is_err());
    }
}

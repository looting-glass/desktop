//! Enums that the config, the trade API or QML know by name ("any", "deadly", "searchError"). Each
//! lists its variants' names once, in `named_enum!`, and gets the rest from it.

/// `named_enum!(Type, "what it is", { Variant => "name", … })` gives `Type`:
/// - `Type::ALL`, every variant in order, and `Type::name`, a variant's name;
/// - `FromStr` and `TryFrom<String>`, from a name, failing with "no <what it is> named …";
/// - `From<Type> for &'static str`;
///
/// so `#[serde(into = "&'static str", try_from = "String")]` reads and writes it by name. An enum
/// that's only named, not parsed, gets the same small set rather than a second form of the macro.
macro_rules! named_enum {
    ($type:ident, $what:literal, { $($variant:ident => $name:literal),+ $(,)? }) => {
        impl $type {
            pub const ALL: [$type; [$(stringify!($variant)),+].len()] = [$($type::$variant),+];

            pub fn name(self) -> &'static str {
                match self {
                    $($type::$variant => $name),+
                }
            }
        }

        impl std::str::FromStr for $type {
            type Err = anyhow::Error;

            fn from_str(name: &str) -> anyhow::Result<Self> {
                Self::ALL.into_iter().find(|v| v.name() == name).ok_or_else(|| anyhow::anyhow!("no {} named {name:?}", $what))
            }
        }

        impl TryFrom<String> for $type {
            type Error = anyhow::Error;

            fn try_from(name: String) -> anyhow::Result<Self> {
                name.parse()
            }
        }

        impl From<$type> for &'static str {
            fn from(value: $type) -> Self {
                value.name()
            }
        }
    };
}

pub(crate) use named_enum;

#[cfg(test)]
mod tests {
    #[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(into = "&'static str", try_from = "String")]
    enum Weather {
        Clear,
        Raining,
    }

    named_enum!(Weather, "weather", { Clear => "clear", Raining => "rain" });

    #[test]
    fn variants_go_by_their_names_both_ways() {
        assert_eq!(Weather::ALL.iter().map(|w| w.name()).collect::<Vec<_>>(), ["clear", "rain"]);
        assert_eq!("rain".parse::<Weather>().unwrap(), Weather::Raining);
        assert_eq!(serde_json::to_string(&Weather::Clear).unwrap(), r#""clear""#);
        assert_eq!(serde_json::from_str::<Weather>(r#""rain""#).unwrap(), Weather::Raining);
    }

    #[test]
    fn an_unknown_name_says_what_it_isnt() {
        assert_eq!("Rain".parse::<Weather>().unwrap_err().to_string(), r#"no weather named "Rain""#);
    }
}

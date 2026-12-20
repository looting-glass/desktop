//! The window a left click on the tray icon opens, chosen in Settings → Shortcuts. Both platforms'
//! trays send their click here (`clicked`), so the choice is made in one place.

use crate::config::Config;
use crate::named_enum::named_enum;
use crate::{Event, send_event};
use serde::{Deserialize, Serialize};

/// The window a click on the tray icon opens, written in the config by the name of the shortcut
/// that opens the same window (`click = "manual-check"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub enum TrayClick {
    /// What a click opened before it could be chosen.
    #[default]
    Currency,
    ManualCheck,
    Settings,
}

named_enum!(TrayClick, "tray click", { Currency => "currency", ManualCheck => "manual-check", Settings => "settings" });

impl TrayClick {
    /// The window as Settings names it.
    pub fn title(self) -> &'static str {
        match self {
            Self::Currency => "Currency",
            Self::ManualCheck => "Manual check",
            Self::Settings => "Settings",
        }
    }

    /// The event that opens the window.
    pub fn event(self) -> Event {
        match self {
            Self::Currency => Event::OpenCurrency,
            Self::ManualCheck => Event::OpenManual,
            Self::Settings => Event::OpenSettings,
        }
    }
}

/// A window Settings → Shortcuts offers for the click: its name in the config, and its title.
#[derive(Debug, Serialize)]
pub struct Choice {
    value: &'static str,
    text: &'static str,
}

/// Every window a click can open, for Settings → Shortcuts, so the page lists no names of its own.
pub fn choices() -> Vec<Choice> {
    TrayClick::ALL.into_iter().map(|click| Choice { value: click.name(), text: click.title() }).collect()
}

/// The tray icon was clicked: open the window the player chose for it.
pub fn clicked() {
    send_event(Config::current().tray.click.event());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_choice_opens_its_window() {
        assert_eq!(TrayClick::Currency.event(), Event::OpenCurrency);
        assert_eq!(TrayClick::ManualCheck.event(), Event::OpenManual);
        assert_eq!(TrayClick::Settings.event(), Event::OpenSettings);
    }

    #[test]
    fn each_choice_opens_what_the_shortcut_of_its_name_opens() {
        let shortcuts = crate::shortcut_list::all(&[]);
        for click in TrayClick::ALL {
            let shortcut = shortcuts.iter().find(|s| s.id == click.name()).unwrap_or_else(|| panic!("no shortcut {}", click.name()));
            assert_eq!(click.event(), shortcut.event, "{}", click.name());
        }
    }

    #[test]
    fn settings_offers_every_window_by_its_config_name() {
        assert_eq!(
            serde_json::to_value(choices()).unwrap(),
            serde_json::json!([
                { "value": "currency", "text": "Currency" },
                { "value": "manual-check", "text": "Manual check" },
                { "value": "settings", "text": "Settings" },
            ])
        );
    }

    #[test]
    fn goes_by_its_shortcuts_name_in_the_config() {
        for (click, name) in [(TrayClick::Currency, "\"currency\""), (TrayClick::ManualCheck, "\"manual-check\"")] {
            assert_eq!(serde_json::to_string(&click).unwrap(), name);
            assert_eq!(serde_json::from_str::<TrayClick>(name).unwrap(), click);
        }
        assert!(serde_json::from_str::<TrayClick>("\"manual\"").is_err());
    }
}

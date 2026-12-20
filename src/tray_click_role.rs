//! What each row of the tray click's choices reads from its `TrayClick`: the roles of the
//! `TrayClicks` model (`tray_clicks_model.rs`), decided here where `cargo test` reaches them.

use crate::list_model::RoleValue;
use crate::named_enum::named_enum;
use crate::tray_click::TrayClick;

/// A value of a window a click on the tray icon can open, as Settings → Shortcuts offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayClickRole {
    Name,
    Title,
}

// The names the Shortcuts page's box reads by (`valueRole: "name"`, `textRole: "title"`).
named_enum!(TrayClickRole, "tray click role", { Name => "name", Title => "title" });

impl TrayClickRole {
    /// What `click` shows for this role.
    pub fn value(self, click: &TrayClick) -> RoleValue<'static> {
        match self {
            TrayClickRole::Name => RoleValue::Text(click.name()),
            TrayClickRole::Title => RoleValue::Text(click.title()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_offers_its_config_name_and_the_title_settings_shows() {
        let offered = |click: TrayClick| TrayClickRole::ALL.map(|role| role.value(&click));
        assert_eq!(offered(TrayClick::Currency), [RoleValue::Text("currency"), RoleValue::Text("Currency")]);
        assert_eq!(offered(TrayClick::ManualCheck), [RoleValue::Text("manual-check"), RoleValue::Text("Manual check")]);
        assert_eq!(offered(TrayClick::Settings), [RoleValue::Text("settings"), RoleValue::Text("Settings")]);
    }
}

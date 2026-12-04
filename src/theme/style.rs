//! The Qt Quick style the windows are drawn with, chosen once before the first window opens.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// KDE's own (`org.kde.desktop`): follows the KDE colour scheme, but ignores most of a palette
    /// the app sets.
    Breeze,
    /// Fusion, or another style the user forced: draws from the palette, so it shows any theme.
    Fusion,
}

const BREEZE: &str = "org.kde.desktop";

impl Style {
    /// Breeze only where it exists (Linux) and only for the System theme. `forced` is a style
    /// set from outside (`QT_QUICK_CONTROLS_STYLE`, or Fusion for `LOOTINGGLASS_FUSION`), which
    /// wins, so the windows know which style they really get.
    pub fn choose(linux: bool, follows_desktop: bool, forced: Option<&str>) -> Self {
        let breeze = match forced {
            Some(style) => style == BREEZE,
            None => linux && follows_desktop,
        };
        if breeze { Style::Breeze } else { Style::Fusion }
    }

    /// The Qt Quick style to set at start, or None when the user set one with
    /// `QT_QUICK_CONTROLS_STYLE`, which stays as it is.
    pub fn to_set(self, user_style: bool) -> Option<&'static std::ffi::CStr> {
        match (user_style, self) {
            (true, _) => None,
            (false, Style::Breeze) => Some(c"org.kde.desktop"),
            (false, Style::Fusion) => Some(c"Fusion"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breeze_only_for_the_system_theme_on_linux() {
        assert_eq!(Style::choose(true, true, None), Style::Breeze);
        assert_eq!(Style::choose(true, false, None), Style::Fusion, "app themes need Fusion");
        assert_eq!(Style::choose(false, true, None), Style::Fusion, "no Breeze on Windows");
    }

    #[test]
    fn the_style_is_set_unless_the_user_set_one() {
        assert_eq!(Style::Breeze.to_set(false), Some(c"org.kde.desktop"));
        assert_eq!(Style::Fusion.to_set(false), Some(c"Fusion"));
        assert_eq!(Style::Fusion.to_set(true), None, "QT_QUICK_CONTROLS_STYLE stays");
    }

    #[test]
    fn a_forced_style_wins() {
        assert_eq!(Style::choose(true, true, Some("Fusion")), Style::Fusion, "LOOTINGGLASS_FUSION");
        assert_eq!(Style::choose(true, true, Some("Material")), Style::Fusion);
        assert_eq!(Style::choose(true, false, Some(BREEZE)), Style::Breeze, "Breeze forced by hand");
    }
}

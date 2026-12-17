//! The player's home folder, hidden in text that leaves their machine. Its path holds their user
//! name (`C:\Users\Anna`, `/home/anna`), and the log is meant to be attached to a public bug report.

use std::borrow::Cow;
use std::path::Path;

/// The home folder, as it starts the paths in log lines (`/home/anna/`, `C:\Users\Anna\`), and
/// the `~` it's written as instead. The separator after it keeps a neighbour such as
/// `/home/annabelle` as it is.
pub struct HomeFolder(Option<(String, &'static str)>);

impl HomeFolder {
    /// The home folder to hide; none, or one at the root, hides nothing.
    pub fn new(home: Option<&Path>) -> HomeFolder {
        let Some(home) = home else {
            return HomeFolder(None);
        };
        // `HOME=/home/anna/` is as valid as without the slash. Trimmed as text rather than rebuilt
        // from its components, which on Windows would turn a `/` into `\`.
        let written = home.to_string_lossy();
        let (separator, tilde) = if written.contains('\\') { ('\\', "~\\") } else { ('/', "~/") };
        let home = written.trim_end_matches(['/', '\\']);
        // A home at the root (`HOME=/` for a service, or a drive such as `C:\`) would turn every
        // path into one starting with `~`. Decided on the text, which reads the same on every
        // platform, where `Path` sees no root in `C:\` on Linux.
        if home.is_empty() || home.ends_with(':') {
            return HomeFolder(None);
        }
        HomeFolder(Some((format!("{home}{separator}"), tilde)))
    }

    /// `text` with the home folder written as `~`.
    pub fn hide<'a>(&self, text: &'a str) -> Cow<'a, str> {
        match &self.0 {
            Some((folder, tilde)) if text.contains(folder.as_str()) => Cow::Owned(text.replace(folder.as_str(), tilde)),
            _ => Cow::Borrowed(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_folder_is_written_as_a_tilde() {
        let home = HomeFolder::new(Some(Path::new("/home/anna")));
        assert_eq!(
            home.hide("migrated settings from /home/anna/.config/glimmer/config.toml"),
            "migrated settings from ~/.config/glimmer/config.toml"
        );
        assert_eq!(home.hide("wrote /home/anna/a and /home/anna/b"), "wrote ~/a and ~/b", "every time it's named");
        assert!(matches!(home.hide("search: 5 matches"), Cow::Borrowed(_)), "a line without it is left as it is");
        assert_eq!(home.hide("/home/annabelle/notes.txt"), "/home/annabelle/notes.txt", "only that folder");
    }

    #[test]
    fn a_home_folder_set_with_a_trailing_slash_is_hidden_too() {
        assert_eq!(HomeFolder::new(Some(Path::new("/home/anna/"))).hide("/home/anna/.config/x"), "~/.config/x");
    }

    #[test]
    fn a_windows_home_folder_is_hidden() {
        let home = HomeFolder::new(Some(Path::new(r"C:\Users\Anna")));
        assert_eq!(
            home.hide(r"moving C:\Users\Anna\AppData\Local\lootingglass\lootingglass.exe aside"),
            r"moving ~\AppData\Local\lootingglass\lootingglass.exe aside"
        );
    }

    #[test]
    fn a_windows_home_folder_set_with_a_trailing_backslash_is_hidden_too() {
        assert_eq!(HomeFolder::new(Some(Path::new(r"C:\Users\Anna\"))).hide(r"C:\Users\Anna\AppData"), r"~\AppData");
    }

    #[test]
    fn a_home_folder_at_the_root_or_unknown_hides_nothing() {
        assert_eq!(HomeFolder::new(Some(Path::new("/"))).hide("/usr/bin/lootingglass"), "/usr/bin/lootingglass");
        assert_eq!(HomeFolder::new(Some(Path::new(r"C:\"))).hide(r"C:\Games\poe"), r"C:\Games\poe");
        assert_eq!(HomeFolder::new(None).hide("/home/anna"), "/home/anna");
    }
}

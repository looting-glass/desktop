//! The player's home folder, hidden in text that leaves their machine. Its path holds their user
//! name (`C:\Users\Anna`, `/home/anna`), and the log is meant to be attached to a public bug report.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// The home folder, as it starts the paths in log lines, each with the `~` it's written as: with
/// forward slashes, and on Windows also with backslashes, as Windows writes it (a
/// `file:///C:/Users/Anna/…` URL has forward ones). The separator after it keeps a neighbour such
/// as `/home/annabelle` as it is.
pub struct HomeFolder(Vec<(String, &'static str)>);

impl HomeFolder {
    pub fn new(home: Option<&Path>) -> HomeFolder {
        // A home at the root (`HOME=/` for a service) would turn every `/` into `~`.
        let Some(home) = home.filter(|h| h.parent().is_some()) else {
            return HomeFolder(Vec::new());
        };
        // `HOME=/home/anna/` is as valid as without the slash; the components drop it.
        let home = home.components().collect::<PathBuf>().display().to_string();
        let forward = home.replace('\\', "/");
        let mut folders = vec![(format!("{forward}/"), "~/")];
        if forward != home {
            folders.push((format!("{home}\\"), "~\\"));
        }
        HomeFolder(folders)
    }

    /// `text` with the home folder written as `~`.
    pub fn hide<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut text = Cow::Borrowed(text);
        for (folder, tilde) in &self.0 {
            if text.contains(folder.as_str()) {
                text = Cow::Owned(text.replace(folder.as_str(), tilde));
            }
        }
        text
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
    fn a_windows_home_folder_is_hidden_with_either_slash() {
        let home = HomeFolder::new(Some(Path::new(r"C:\Users\Anna")));
        assert_eq!(
            home.hide(r"moving C:\Users\Anna\AppData\Local\lootingglass\lootingglass.exe aside"),
            r"moving ~\AppData\Local\lootingglass\lootingglass.exe aside"
        );
        assert_eq!(home.hide("file:///C:/Users/Anna/AppData/Roaming/lootingglass/"), "file:///~/AppData/Roaming/lootingglass/");
    }

    #[test]
    fn a_home_folder_at_the_root_or_unknown_hides_nothing() {
        assert_eq!(HomeFolder::new(Some(Path::new("/"))).hide("/usr/bin/lootingglass"), "/usr/bin/lootingglass");
        assert_eq!(HomeFolder::new(None).hide("/home/anna"), "/home/anna");
    }
}

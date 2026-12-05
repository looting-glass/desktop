//! Where the file of binds goes: beside the user's own config unless they choose another place
//! when it's set up.

use crate::platform::linux::hyprland::Syntax;
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

/// `lootingglass.conf` or `lootingglass.lua` in the folder of the user's config.
pub fn suggested(syntax: &dyn Syntax, config_dir: &Path) -> PathBuf {
    config_dir.join("lootingglass").with_extension(extension(syntax))
}

/// The file the user typed, with `~/` for their home folder. It must be a full path, and of the
/// config language Hyprland runs: Hyprland reads a sourced file in that language.
pub fn chosen(text: &str, syntax: &dyn Syntax, home: &Path) -> Result<PathBuf> {
    let text = text.trim();
    let path = match text.strip_prefix("~/") {
        Some(in_home) => home.join(in_home),
        None => PathBuf::from(text),
    };
    let extension = extension(syntax);
    if !path.is_absolute() {
        bail!("Enter the full path of the file, such as ~/.config/hypr/lootingglass.{extension}.");
    }
    if path.extension().and_then(|e| e.to_str()) != Some(extension) {
        bail!("Your Hyprland config is {}, so the file needs to end in .{extension}.", syntax.file_name());
    }
    Ok(path)
}

/// `path` as Settings shows it, with `~/` for the home folder, which `chosen` reads back.
pub fn shown(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(in_home) => format!("~/{}", in_home.display()),
        Err(_) => path.display().to_string(),
    }
}

/// "lua" or "conf", like the user's own config.
fn extension(syntax: &dyn Syntax) -> &'static str {
    syntax.file_name().rsplit_once('.').map_or("", |(_, extension)| extension)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::linux::hyprland::{Hyprlang, Lua};

    #[test]
    fn the_file_goes_beside_the_users_config() {
        let dir = Path::new("/home/me/.config/hypr");
        assert_eq!(suggested(&Lua, dir), Path::new("/home/me/.config/hypr/lootingglass.lua"));
        assert_eq!(suggested(&Hyprlang, dir), Path::new("/home/me/.config/hypr/lootingglass.conf"));
    }

    #[test]
    fn a_chosen_file_may_start_from_home() {
        let home = Path::new("/home/me");
        assert_eq!(chosen(" ~/dots/lg.conf ", &Hyprlang, home).unwrap(), Path::new("/home/me/dots/lg.conf"));
        assert_eq!(chosen("/etc/hypr/lg.lua", &Lua, home).unwrap(), Path::new("/etc/hypr/lg.lua"));
    }

    #[test]
    fn files_in_home_are_shown_from_it_and_read_back() {
        let home = Path::new("/home/me");
        let file = Path::new("/home/me/.config/hypr/lootingglass.lua");
        assert_eq!(shown(file, home), "~/.config/hypr/lootingglass.lua");
        assert_eq!(chosen(&shown(file, home), &Lua, home).unwrap(), file);
        assert_eq!(shown(Path::new("/etc/hypr/lg.lua"), home), "/etc/hypr/lg.lua");
    }

    #[test]
    fn a_chosen_file_needs_a_full_path_in_hyprlands_language() {
        let home = Path::new("/home/me");
        let error = |text: &str, syntax: &dyn Syntax| chosen(text, syntax, home).unwrap_err().to_string();
        assert_eq!(error("", &Lua), "Enter the full path of the file, such as ~/.config/hypr/lootingglass.lua.");
        assert_eq!(error("lg.lua", &Lua), "Enter the full path of the file, such as ~/.config/hypr/lootingglass.lua.");
        assert_eq!(error("~/lg.conf", &Lua), "Your Hyprland config is hyprland.lua, so the file needs to end in .lua.");
        assert_eq!(error("~/lg", &Hyprlang), "Your Hyprland config is hyprland.conf, so the file needs to end in .conf.");
    }
}

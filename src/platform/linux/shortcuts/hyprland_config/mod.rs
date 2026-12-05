//! Hyprland: the portal registers our shortcuts, but Hyprland doesn't let apps choose their
//! keys. Its config, `hyprland.conf` or (from 0.55) `hyprland.lua`, binds them instead: by hand,
//! or in a file Looting Glass writes from *Settings → Shortcuts* (`binds_file`) once the user has
//! set it up and added the line that sources it. Looting Glass never reads or changes the user's
//! own config: it learns from `hyprctl binds -j` whether the file is loaded (`loaded_binds`).
//! EXPERIMENTAL, not yet tested on a real Hyprland session.

mod binds_file;
mod file_path;
mod hypr_keys;
mod loaded_binds;

use super::qt_keys::key_text;
use crate::config::{Config, HyprlandConfig};
use crate::platform::linux::APP_ID;
use crate::platform::linux::hyprland::{self, Syntax};
use crate::platform::{BindHelp, ShortcutCheck, ShortcutFile, ShortcutList};
use crate::shortcut_list::{self, Shortcut};
use anyhow::{Context, Result};
use hypr_keys::HyprKeys;
use loaded_binds::LoadedBinds;
use std::path::{Path, PathBuf};

/// A bind for each shortcut in the config language Hyprland runs, with its preferred key or a
/// placeholder to replace.
pub fn bind_help(syntax: &dyn Syntax) -> BindHelp {
    BindHelp {
        text: format!(
            "Hyprland binds global shortcuts in {}. Add a line for each one you want, with your own keys:",
            syntax.file_name()
        ),
        snippet: super::snippet(&super::shortcuts(), syntax.comment(), |def| syntax.bind(def.default_keys, &format!("{APP_ID}:{}", def.id))),
        desktop_editor: false,
    }
}

/// Our shortcuts for Settings. Until the file is set up, as the user binds them by hand, with
/// the file offered; after, with their keys to record.
pub async fn list() -> ShortcutList {
    let syntax = hyprland::syntax().await;
    let cfg = crate::config();
    let shortcuts = shortcut_list::all(&cfg.chat.commands);
    let loaded = loaded_binds().await;
    let bound_elsewhere = loaded_binds::bound_elsewhere_warning(&loaded.as_ref().map(LoadedBinds::bound_elsewhere).unwrap_or_default(), &shortcuts);
    let Some(file) = &cfg.hyprland.file else {
        let path = file_path::suggested(syntax, &config_dir());
        let file = ShortcutFile { path: file_path::shown(&path, &home()), bound_elsewhere, ..Default::default() };
        return ShortcutList { file: Some(file), ..super::portal_list(bind_help(syntax)).await };
    };
    let error = restore().await.err().map(|e| format!("{e:#}")).unwrap_or_default();
    let binds = binds_file::binds(&shortcuts, &cfg.hyprland.keys);
    let loads_all = loaded.is_some_and(|loaded| loaded.loads_all(&binds));
    let shown = file_path::shown(file, &home());
    ShortcutList {
        editable_here: true,
        // Hyprland's binds stay global: it has no way to switch them with the window in front.
        game_only: false,
        bind_help: BindHelp {
            text: format!(
                "Click a shortcut and press the keys you want (Esc cancels, Backspace clears). Save writes them to {shown} and reloads Hyprland."
            ),
            ..Default::default()
        },
        rows: super::rows(|id| {
            let shortcut = shortcuts.iter().find(|s| s.id == id);
            cfg.hyprland.keys.keys(id, shortcut.and_then(|s| s.default_keys))
        }),
        error,
        file: Some(ShortcutFile {
            path: shown,
            set_up: true,
            source_line: if loads_all { String::new() } else { syntax.source(file, &config_dir()) },
            bound_elsewhere,
        }),
    }
}

/// What `hyprctl binds -j` says about our shortcuts, or None when Hyprland couldn't be asked.
async fn loaded_binds() -> Option<LoadedBinds> {
    match hyprland::binds().await.and_then(|json| LoadedBinds::parse(&json)) {
        Ok(loaded) => Some(loaded),
        Err(e) => {
            log::warn!("hyprctl binds: {e:#}");
            None
        }
    }
}

/// How a recorded key reads, or why Hyprland can't bind it.
pub fn check(id: &str, key: i32) -> ShortcutCheck {
    let keys = key_text(key);
    let refused = if key != 0 && HyprKeys::parse(&keys).is_none() {
        format!("Hyprland has no name for {keys}, so it can't be a shortcut there.")
    } else {
        String::new()
    };
    ShortcutCheck { id: id.into(), key, keys, refused, ..Default::default() }
}

/// Give the shortcuts their recorded keys (Qt key combinations, 0 = none), save them and write
/// the file.
pub async fn set(keys: &[(&Shortcut, i32)]) -> Result<()> {
    save(|hyprland| {
        for (shortcut, key) in keys {
            hyprland.keys.set(&shortcut.id, key_text(*key));
        }
    })
    .await?;
    sync().await
}

/// Set the file up where the user chose (`text`, "~/" for home), and write it.
pub async fn use_file(text: &str) -> Result<()> {
    let file = file_path::chosen(text, hyprland::syntax().await, &home())?;
    save(|hyprland| hyprland.file = Some(file)).await?;
    sync().await
}

/// Write the file again if it's missing, such as deleted by hand. No reload: no keys changed, and
/// Hyprland keeps the binds it loaded until its config is next reloaded.
pub async fn restore() -> Result<()> {
    let Some(file) = crate::config().hyprland.file else {
        return Ok(());
    };
    if tokio::fs::try_exists(&file).await.unwrap_or(false) {
        return Ok(());
    }
    write_current(&file).await
}

/// After a save: write the file when its binds changed, and have Hyprland reload.
pub async fn sync() -> Result<()> {
    let Some(file) = crate::config().hyprland.file else {
        return Ok(());
    };
    // Unreadable counts as missing: the file is ours, written whole.
    let on_disk = tokio::fs::read_to_string(&file).await.ok();
    if !binds_file::changed(on_disk.as_deref(), &current_contents().await) {
        return Ok(());
    }
    write_current(&file).await?;
    hyprland::reload().await
}

/// The file's contents for the config as it is now.
async fn current_contents() -> String {
    let cfg = crate::config();
    binds_file::contents(hyprland::syntax().await, &shortcut_list::all(&cfg.chat.commands), &cfg.hyprland.keys)
}

/// Write the file from the config as it is by its turn: one write at a time, so a later save's
/// binds can't be overwritten by an earlier one's.
async fn write_current(file: &Path) -> Result<()> {
    static WRITING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = WRITING.lock().await;
    write(file, &current_contents().await).await.with_context(|| format!("Couldn't write {}", file.display()))?;
    log::info!("wrote {}", file.display());
    Ok(())
}

async fn write(file: &Path, contents: &str) -> Result<()> {
    if let Some(dir) = file.parent() {
        tokio::fs::create_dir_all(dir).await?;
    }
    tokio::fs::write(file, contents).await?;
    Ok(())
}

/// Change Hyprland's part of the config, and save the config.
async fn save(change: impl FnOnce(&mut HyprlandConfig)) -> Result<()> {
    change(&mut crate::CONFIG.lock().unwrap().hyprland);
    tokio::task::spawn_blocking(|| Config::save_current(crate::config)).await?.context("Couldn't save the shortcuts")
}

/// The folder of the user's Hyprland config.
fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| home().join(".config")).join("hypr")
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::linux::hyprland::{Hyprlang, Lua};

    #[test]
    fn price_check_gets_its_usual_key_in_either_language() {
        assert_eq!(
            bind_help(&Hyprlang).snippet.lines().next(),
            Some("bind = CTRL, D, global, dev.lootingglass.LootingGlass:price-check   # Price check hovered item")
        );
        assert_eq!(
            bind_help(&Lua).snippet.lines().next(),
            Some(r#"hl.bind("CTRL + D", hl.dsp.global("dev.lootingglass.LootingGlass:price-check"))   -- Price check hovered item"#)
        );
    }

    #[test]
    fn keys_hyprland_has_no_name_for_are_refused() {
        let ctrl_d = check("price-check", 0x0400_0044);
        assert_eq!((ctrl_d.keys.as_str(), ctrl_d.refused.as_str()), ("Ctrl+D", ""));
        let media = check("price-check", 0x0100_0080);
        assert_eq!(media.refused, "Hyprland has no name for 0x1000080, so it can't be a shortcut there.");
        assert_eq!(check("price-check", 0).refused, "", "clearing is always fine");
    }
}

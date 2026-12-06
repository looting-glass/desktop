//! KWin scripts: what Looting Glass asks of KDE's window manager, which Wayland apps can't do
//! themselves (activate another window, hear when the active window changes). A script is a file
//! KWin loads and runs; it reports back to our D-Bus connection with `callDBus`.

use crate::detect::STEAM_APPS;
use crate::platform::linux::GAME_TITLE;
use anyhow::{Context, Result};
use ashpd::zbus::Connection;

/// A script function `isGame(w)`: whether window `w` is Path of Exile, by its title or Steam app.
pub fn is_game_function() -> String {
    let steam_apps = STEAM_APPS.map(|(id, _)| id).join("|");
    format!(r#"const isGame = w => /{GAME_TITLE}/.test(w.caption) || /pathofexile|steam_app_({steam_apps})$/i.test(w.resourceClass);"#)
}

/// A script function `isOurs(w)`: whether window `w` is one of Looting Glass's (the overlay,
/// Settings, …), by its process: the overlay is a layer-shell surface, which KWin doesn't report
/// under our app id.
pub fn is_ours_function() -> String {
    let pid = std::process::id();
    format!(r#"const isOurs = w => w.pid === {pid};"#)
}

/// Load `source` into KWin as the script `name` (unloading an earlier one of that name, so KWin
/// hands out a fresh id) and run it. The file goes in our state folder.
pub async fn run(conn: &Connection, name: &str, source: &str) -> Result<()> {
    let path = dirs::state_dir().unwrap_or_else(std::env::temp_dir).join(format!("lootingglass/{name}.js"));
    std::fs::create_dir_all(path.parent().context("script folder")?)?;
    std::fs::write(&path, source)?;
    unload(conn, name).await;
    let reply = conn
        .call_method(
            Some("org.kde.KWin"),
            "/Scripting",
            Some("org.kde.kwin.Scripting"),
            "loadScript",
            &(path.to_string_lossy().as_ref(), name),
        )
        .await
        .context("loadScript")?;
    let id: i32 = reply.body().deserialize()?;
    let script_path = format!("/Scripting/Script{id}");
    conn.call_method(Some("org.kde.KWin"), script_path.as_str(), Some("org.kde.kwin.Script"), "run", &()).await.context("run")?;
    Ok(())
}

/// Unload the script `name`, if it's loaded. Failing is fine: then it wasn't.
pub async fn unload(conn: &Connection, name: &str) {
    let _ = conn.call_method(Some("org.kde.KWin"), "/Scripting", Some("org.kde.kwin.Scripting"), "unloadScript", &(name,)).await;
}

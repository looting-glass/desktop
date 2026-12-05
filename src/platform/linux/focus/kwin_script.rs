//! Give keyboard focus back to the game via a one-shot KWin script, which reports the window it
//! found back to us over D-Bus.
//!
//! The overlay takes keyboard focus (so Esc/Space work). When a layer-shell surface closes,
//! KWin does not reliably refocus the game (it may pick a window on another output), and
//! Wayland clients cannot activate other windows themselves.

use crate::detect::STEAM_APPS;
use crate::platform::GameWindow;
use crate::platform::linux::GAME_TITLE;
use anyhow::{Context, Result};
use ashpd::zbus::message::Type;
use ashpd::zbus::{Connection, MessageStream};
use futures_util::StreamExt;
use std::time::Duration;

const SCRIPT_NAME: &str = "lootingglass-focus-game";
/// Where the script's report arrives: our connection's unique name, this path and member.
const REPORT_PATH: &str = "/dev/lootingglass/GameWindow";
const REPORT_INTERFACE: &str = "dev.lootingglass.GameWindow";
const REPORT_MEMBER: &str = "Report";
/// KWin runs the script and delivers its call within a millisecond or two; the wait only matters
/// when the call is lost.
const REPORT_WAIT: Duration = Duration::from_millis(300);

/// The script for a run whose report goes to the connection named `reply_to`. It prefers the active
/// window when that's the game (with both games open, it's the one being played), and always
/// reports, with empty strings when there's no game window.
fn script(reply_to: &str) -> String {
    let steam_apps = STEAM_APPS.map(|(id, _)| id).join("|");
    format!(
        r#"
const isGame = w => /{GAME_TITLE}/.test(w.caption) || /pathofexile|steam_app_({steam_apps})$/i.test(w.resourceClass);
const active = workspace.activeWindow;
const w = active && isGame(active) ? active : workspace.windowList().find(isGame);
if (w && active !== w) workspace.activeWindow = w;
callDBus("{reply_to}", "{REPORT_PATH}", "{REPORT_INTERFACE}", "{REPORT_MEMBER}", w ? w.resourceClass : "", w ? w.caption : "");
"#
    )
}

pub async fn focus_game() -> Option<GameWindow> {
    run().await.inspect_err(|e| log::warn!("could not refocus the game via KWin: {e:#}")).ok().flatten()
}

async fn run() -> Result<Option<GameWindow>> {
    let conn = Connection::session().await?;
    let reply_to = conn.unique_name().context("no unique bus name")?.to_string();
    // Listen before the script runs, so its report can't arrive first.
    let reports = MessageStream::from(&conn);
    let path = dirs::state_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("lootingglass/focus-game.js");
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, script(&reply_to))?;
    // A previous run may have left the script loaded; unload so loadScript returns a fresh id.
    unload(&conn).await;
    let reply = conn
        .call_method(
            Some("org.kde.KWin"),
            "/Scripting",
            Some("org.kde.kwin.Scripting"),
            "loadScript",
            &(path.to_string_lossy().as_ref(), SCRIPT_NAME),
        )
        .await
        .context("loadScript")?;
    let id: i32 = reply.body().deserialize()?;
    let script_path = format!("/Scripting/Script{id}");
    conn.call_method(Some("org.kde.KWin"), script_path.as_str(), Some("org.kde.kwin.Script"), "run", &())
        .await
        .context("run")?;
    let window = tokio::time::timeout(REPORT_WAIT, report(&conn, reports)).await;
    unload(&conn).await;
    window.context("no report from the KWin script")
}

/// Unload our script, if it's loaded. Failing is fine: then it wasn't.
async fn unload(conn: &Connection) {
    let _ = conn
        .call_method(Some("org.kde.KWin"), "/Scripting", Some("org.kde.kwin.Scripting"), "unloadScript", &(SCRIPT_NAME,))
        .await;
}

/// The window in the script's `Report(class, caption)` call, answered so KWin doesn't wait on it;
/// `None` when the script found no game window.
async fn report(conn: &Connection, mut messages: MessageStream) -> Option<GameWindow> {
    while let Some(message) = messages.next().await {
        let Ok(message) = message else { continue };
        let header = message.header();
        let is_report = header.message_type() == Type::MethodCall
            && header.path().is_some_and(|p| p.as_str() == REPORT_PATH)
            && header.member().is_some_and(|m| m.as_str() == REPORT_MEMBER);
        if !is_report {
            continue;
        }
        let _ = conn.reply(&header, &()).await;
        return match message.body().deserialize::<(String, String)>() {
            Ok((class, title)) if !title.is_empty() => Some(GameWindow { class, title }),
            Ok(_) => None,
            Err(e) => {
                log::warn!("unexpected report from the KWin script: {e}");
                None
            }
        };
    }
    None
}

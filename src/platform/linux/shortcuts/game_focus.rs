//! Whether the game is in front, as KWin sees it: a script stays loaded while Looting Glass runs
//! and tells us each time the active window changes, so the game shortcuts (`shortcut_list::Scope`)
//! take their keys only then. Looting Glass's own windows count as the game's: the overlay has the
//! keyboard after a check, and the next one should still work.

use crate::platform::linux::kwin;
use anyhow::{Context, Result};
use ashpd::zbus::message::Type;
use ashpd::zbus::{Connection, MessageStream};
use futures_util::StreamExt;

const SCRIPT_NAME: &str = "lootingglass-game-focus";
/// Where the script's reports arrive: our connection's unique name, this path and member.
const REPORT_PATH: &str = "/dev/lootingglass/GameFocus";
const REPORT_INTERFACE: &str = "dev.lootingglass.GameFocus";
const REPORT_MEMBER: &str = "InFront";

/// The script for reports to the connection named `reply_to`: one now, and one on every change.
fn script(reply_to: &str) -> String {
    let (is_game, is_ours) = (kwin::is_game_function(), kwin::is_ours_function());
    format!(
        r#"
{is_game}
{is_ours}
const report = w => callDBus("{reply_to}", "{REPORT_PATH}", "{REPORT_INTERFACE}", "{REPORT_MEMBER}", !!w && (isGame(w) || isOurs(w)));
workspace.windowActivated.connect(report);
report(workspace.activeWindow);
"#
    )
}

/// Call `in_front` with whether the game is in front now, and again on every change, for as long
/// as Looting Glass runs.
pub async fn watch(in_front: impl Fn(bool)) -> Result<()> {
    let conn = Connection::session().await?;
    let reply_to = conn.unique_name().context("no unique bus name")?.to_string();
    // Listen before the script runs, so its first report can't arrive first.
    let mut messages = MessageStream::from(&conn);
    kwin::run(&conn, SCRIPT_NAME, &script(&reply_to)).await?;
    let mut last = None;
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
        match message.body().deserialize::<bool>() {
            // Activations between two other windows report the same; only changes matter.
            Ok(now) if last != Some(now) => {
                last = Some(now);
                in_front(now);
            }
            Ok(_) => {}
            Err(e) => log::warn!("unexpected report from the game focus script: {e}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_reports_the_game_and_our_own_windows_as_in_front() {
        let s = script(":1.42");
        assert!(s.contains("workspace.windowActivated.connect(report)"), "on every change");
        assert!(s.contains("report(workspace.activeWindow)"), "and once at start");
        assert!(s.contains(r#"callDBus(":1.42", "/dev/lootingglass/GameFocus", "dev.lootingglass.GameFocus", "InFront""#));
        assert!(s.contains("isGame(w) || isOurs(w)"));
    }
}

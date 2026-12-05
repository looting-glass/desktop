//! Hyprland, through `hyprctl`: the dispatchers the `Hyprctl` key sender and focus providers
//! use, and the syntax of the user's config for the bind help. EXPERIMENTAL, not yet tested on a
//! real Hyprland session.
//!
//! Both follow the config language Hyprland runs: hyprlang (`hyprland.conf`, up to 0.56) or Lua
//! (`hyprland.lua`, from 0.55, and the only one from 0.57), where `hyprctl dispatch` is shorthand
//! for `hl.dispatch(…)`. Each language is a [`Syntax`] in its own file, picked once by asking
//! Hyprland; switching languages with `hyprctl reload full-reset` needs a restart of Looting Glass.

mod hyprlang;
mod lua;

pub use hyprlang::Hyprlang;
pub use lua::Lua;

use super::{GAME_TITLE, cli};
use anyhow::{Result, bail};
use std::path::Path;
use tokio::sync::OnceCell;

/// What we ask Hyprland to do to the game window, each through one of its dispatchers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    /// Send Ctrl+C to the game, which copies the hovered item.
    SendCopy,
    /// Give the game the focus back.
    FocusGame,
}

/// How one of Hyprland's config languages writes what we need.
pub trait Syntax: Sync {
    /// The config file the user binds keys in.
    fn file_name(&self) -> &'static str;
    /// What starts a comment in that file.
    fn comment(&self) -> &'static str;
    /// What follows `hyprctl dispatch` for `action`.
    fn dispatch(&self, action: GameAction) -> Vec<String>;
    /// A line binding the portal shortcut `global` ("app id:shortcut id") to `trigger`, a key in
    /// the portal's notation ("CTRL+SHIFT+F7"), or a placeholder line without one.
    fn bind(&self, trigger: Option<&str>, global: &str) -> String;
    /// A line binding `global` to `trigger` with a `description`, which `hyprctl binds -j` reports
    /// back: it tells the binds of Looting Glass's file from the user's own.
    fn described_bind(&self, trigger: &str, global: &str, description: &str) -> String;
    /// The line that makes the user's config load `file`, given the folder their config is in.
    fn source(&self, file: &Path, config_dir: &Path) -> String;
}

/// The window rule for the game, which both languages take.
fn game_window() -> String {
    format!("title:{GAME_TITLE}")
}

/// The syntax for what `hyprctl eval return` said: "ok" from a Lua config. Hyprlang configs
/// refuse it ("eval is only supported with the lua config manager"), and a hyprctl from before
/// 0.55 prints an error.
fn from_eval(reply: &str) -> &'static dyn Syntax {
    if reply.trim() == "ok" { &Lua } else { &Hyprlang }
}

/// The running Hyprland's syntax, asked for on first use. Only an answer is kept: when hyprctl
/// couldn't be run, the next call asks again.
pub async fn syntax() -> &'static dyn Syntax {
    static SYNTAX: OnceCell<&'static dyn Syntax> = OnceCell::const_new();
    let asked = SYNTAX
        .get_or_try_init(|| async {
            let syntax = from_eval(&cli::run("hyprctl", &["eval", "return"]).await?);
            log::info!("Hyprland config: {}", syntax.file_name());
            anyhow::Ok(syntax)
        })
        .await;
    asked.copied().unwrap_or_else(|e| {
        log::debug!("hyprctl eval: {e:#}");
        &Hyprlang
    })
}

/// The binds Hyprland has loaded, as `hyprctl binds -j` lists them.
pub async fn binds() -> Result<String> {
    cli::run("hyprctl", &["binds", "-j"]).await
}

/// Have Hyprland read its config again, with the files it sources.
pub async fn reload() -> Result<()> {
    ok(&["reload"]).await
}

pub async fn dispatch(action: GameAction) -> Result<()> {
    let args = syntax().await.dispatch(action);
    let mut command = vec!["dispatch"];
    command.extend(args.iter().map(String::as_str));
    ok(&command).await
}

/// Run hyprctl with `args`. It exits successfully even when the request fails, and says so
/// instead of "ok".
async fn ok(args: &[&str]) -> Result<()> {
    let reply = cli::run("hyprctl", args).await?;
    if reply.trim() != "ok" {
        bail!("hyprctl {} failed: {}", args.join(" "), reply.trim());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lua_config_evaluates_lua() {
        assert_eq!(from_eval("ok\n").file_name(), "hyprland.lua");
        assert_eq!(from_eval("eval is only supported with the lua config manager").file_name(), "hyprland.conf");
        assert_eq!(from_eval("unknown request").file_name(), "hyprland.conf", "before 0.55");
    }
}

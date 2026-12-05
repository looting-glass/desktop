//! Pasting a chat line: it goes on the clipboard while the keys paste it, then the player's own
//! clipboard text comes back. The same on every platform; each brings its clipboard and its keys.

use anyhow::Result;
use std::future::Future;

/// A clipboard that holds text. Blocking.
pub trait TextClipboard: Copy + Send + 'static {
    fn read(self) -> Option<String>;
    fn write(self, text: &str) -> Result<()>;
    fn clear(self);
}

/// Put `line` on `clipboard`, run `press` (the keys that paste it), give the game time to read it
/// (`chat::CLIPBOARD_READ`), and put back what the clipboard held: its text, or nothing (an image
/// the player had copied is lost). A failed restore is logged; what's returned is whether the
/// line was sent.
pub async fn with_line_on_clipboard(clipboard: impl TextClipboard, line: String, press: impl Future<Output = Result<()>>) -> Result<()> {
    let previous = tokio::task::spawn_blocking(move || clipboard.read()).await?;
    tokio::task::spawn_blocking(move || clipboard.write(&line)).await??;
    let sent = press.await;
    tokio::time::sleep(crate::chat::CLIPBOARD_READ).await;
    let restored = tokio::task::spawn_blocking(move || match previous {
        Some(text) => clipboard.write(&text),
        None => {
            clipboard.clear();
            Ok(())
        }
    })
    .await;
    match restored {
        Ok(Ok(())) => {}
        Ok(Err(e)) => log::warn!("putting the clipboard back after a chat command: {e:#}"),
        Err(e) => log::warn!("putting the clipboard back after a chat command: {e}"),
    }
    sent
}

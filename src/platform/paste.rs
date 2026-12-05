//! Pasting a chat line: it goes on the clipboard while the keys paste it, then the player's own
//! clipboard text comes back. The same on every platform; each brings its clipboard and its keys.

use anyhow::Result;
use std::future::Future;
use tokio::sync::Mutex;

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
///
/// One chat command at a time: every press runs on a task of its own, and a second one starting
/// while the first pastes would take the first line for the player's text, replace it before its
/// Ctrl+V and put it back last.
pub async fn with_line_on_clipboard(clipboard: impl TextClipboard, line: String, press: impl Future<Output = Result<()>>) -> Result<()> {
    static PASTING: Mutex<()> = Mutex::const_new(());
    let _one_at_a_time = PASTING.lock().await;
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
    if let Err(e) = restored.map_err(anyhow::Error::from).and_then(|restored| restored) {
        log::warn!("putting the clipboard back after a chat command: {e:#}");
    }
    sent
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::bail;
    use std::sync::Mutex;

    /// A clipboard in memory; `None` holds no text (empty, or an image).
    struct Board(Mutex<Option<String>>);

    impl Board {
        const fn empty() -> Board {
            Board(Mutex::new(None))
        }
        fn text(&self) -> Option<String> {
            self.0.lock().unwrap().clone()
        }
        fn set(&self, text: Option<&str>) {
            *self.0.lock().unwrap() = text.map(str::to_string);
        }
    }

    impl TextClipboard for &'static Board {
        fn read(self) -> Option<String> {
            self.text()
        }
        fn write(self, text: &str) -> Result<()> {
            self.set(Some(text));
            Ok(())
        }
        fn clear(self) {
            self.set(None);
        }
    }

    fn run<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(f)
    }

    /// Keys that check the line is on the clipboard when they paste it.
    async fn paste_expecting(board: &'static Board, line: &str) -> Result<()> {
        match board.text() {
            Some(text) if text == line => Ok(()),
            other => bail!("pasted {other:?} instead of {line:?}"),
        }
    }

    #[test]
    fn the_players_text_comes_back_after_the_paste() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        run(with_line_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout"))).unwrap();
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }

    #[test]
    fn a_clipboard_without_text_is_left_empty() {
        static BOARD: Board = Board::empty();
        run(with_line_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout"))).unwrap();
        assert_eq!(BOARD.text(), None, "not left holding the chat line");
    }

    #[test]
    fn the_text_comes_back_when_the_keys_fail_too() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        let failed = run(with_line_on_clipboard(&BOARD, "/hideout".into(), async { bail!("keyboard session ended") }));
        assert!(failed.is_err(), "the failure is what's returned");
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }

    #[test]
    fn two_presses_at_once_paste_one_after_the_other() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        let (first, second) = run(async {
            futures_util::join!(
                with_line_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout")),
                with_line_on_clipboard(&BOARD, "/exit".into(), paste_expecting(&BOARD, "/exit")),
            )
        });
        first.unwrap();
        second.unwrap();
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }
}

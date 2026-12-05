//! Pasting into the game (`game_paste`): the text goes on the clipboard while the keys paste it,
//! then the player's own clipboard text comes back. The same on every platform; each brings its
//! clipboard and its keys.

use crate::game_paste::Paste;
use crate::platform::GameWindow;
use anyhow::{Result, bail};
use std::future::Future;
use tokio::sync::Mutex;

/// A clipboard that holds text. Blocking.
pub trait TextClipboard: Copy + Send + 'static {
    fn read(self) -> Option<String>;
    fn write(self, text: &str) -> Result<()>;
    fn clear(self);
}

/// Paste what `paste_for` gives for the game's window, with `send`, but only while the game has
/// the focus: `focus` brings it to the front and returns its window, or None when it isn't there
/// (or didn't come to the front). Asked before working out the paste and again after it, which can
/// wait on the network (the first stash search of a session loads the game's mod texts) while the
/// player switches windows: keys sent then would go to whatever has the focus, sending a message or
/// replacing text there.
pub async fn focused_paste<Focused, Window, Sent>(
    focus: impl Fn() -> Focused,
    paste_for: impl FnOnce(GameWindow) -> Window,
    send: impl FnOnce(Paste) -> Sent,
) -> Result<()>
where
    Focused: Future<Output = Option<GameWindow>>,
    Window: Future<Output = Result<Paste>>,
    Sent: Future<Output = Result<()>>,
{
    // Not found, or Windows refused to bring it forward: either way it isn't in front.
    let Some(window) = focus().await else {
        bail!("The game isn't in front, so nothing was sent to it.");
    };
    let paste = paste_for(window).await?;
    if focus().await.is_none() {
        bail!("The game isn't in front any more, so nothing was sent to it.");
    }
    send(paste).await
}

/// Put `text` on `clipboard`, run `press` (the keys that paste it), give the game time to read it
/// (`game_paste::CLIPBOARD_READ`), and put back what the clipboard held: its text, or nothing (an
/// image the player had copied is lost). A failed restore is logged; what's returned is whether the
/// text was pasted.
///
/// One paste at a time: every press runs on a task of its own, and a second one starting while the
/// first pastes would take the first one's text for the player's own, replace it before its Ctrl+V
/// and put it back last.
pub async fn with_text_on_clipboard(clipboard: impl TextClipboard, text: String, press: impl Future<Output = Result<()>>) -> Result<()> {
    static PASTING: Mutex<()> = Mutex::const_new(());
    let _one_at_a_time = PASTING.lock().await;
    let previous = tokio::task::spawn_blocking(move || clipboard.read()).await?;
    tokio::task::spawn_blocking(move || clipboard.write(&text)).await??;
    let sent = press.await;
    tokio::time::sleep(crate::game_paste::CLIPBOARD_READ).await;
    let restored = tokio::task::spawn_blocking(move || match previous {
        Some(text) => clipboard.write(&text),
        None => {
            clipboard.clear();
            Ok(())
        }
    })
    .await;
    if let Err(e) = restored.map_err(anyhow::Error::from).and_then(|restored| restored) {
        log::warn!("putting the clipboard back after pasting into the game: {e:#}");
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

    /// Keys that check the text is on the clipboard when they paste it.
    async fn paste_expecting(board: &'static Board, text: &str) -> Result<()> {
        match board.text() {
            Some(now) if now == text => Ok(()),
            other => bail!("pasted {other:?} instead of {text:?}"),
        }
    }

    /// A game window that comes to the front `answers` times in turn (true: found, false: gone).
    fn focus_answering(answers: Vec<bool>) -> impl Fn() -> std::future::Ready<Option<GameWindow>> {
        let answers = std::sync::Mutex::new(answers.into_iter());
        move || {
            let found = answers.lock().unwrap().next().unwrap_or(false);
            std::future::ready(found.then(|| GameWindow { class: "steam_app_2694490".into(), title: "Path of Exile 2".into() }))
        }
    }

    fn hideout() -> Paste {
        crate::chat::paste("/hideout").unwrap()
    }

    #[test]
    fn a_paste_goes_to_the_game_in_front() {
        let sent = std::cell::RefCell::new(None);
        let done = run(focused_paste(focus_answering(vec![true, true]), |_| async { Ok(hideout()) }, |paste| async {
            *sent.borrow_mut() = Some(paste.text);
            Ok(())
        }));
        assert!(done.is_ok());
        assert_eq!(sent.into_inner().as_deref(), Some("/hideout"), "the paste worked out for the game's window");
    }

    #[test]
    fn nothing_is_worked_out_or_sent_without_the_game() {
        let (asked, sent) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
        let done = run(focused_paste(
            focus_answering(vec![false]),
            |_| async {
                asked.set(true);
                Ok(hideout())
            },
            |_| async {
                sent.set(true);
                Ok(())
            },
        ));
        assert_eq!(done.unwrap_err().to_string(), "The game isn't in front, so nothing was sent to it.");
        assert!(!asked.get() && !sent.get());
    }

    #[test]
    fn nothing_is_sent_when_the_player_switched_windows_meanwhile() {
        let sent = std::cell::Cell::new(false);
        let done = run(focused_paste(focus_answering(vec![true, false]), |_| async { Ok(hideout()) }, |_| async {
            sent.set(true);
            Ok(())
        }));
        assert_eq!(done.unwrap_err().to_string(), "The game isn't in front any more, so nothing was sent to it.");
        assert!(!sent.get(), "the keys would have gone to another window");
    }

    #[test]
    fn the_players_text_comes_back_after_the_paste() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        run(with_text_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout"))).unwrap();
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }

    #[test]
    fn a_clipboard_without_text_is_left_empty() {
        static BOARD: Board = Board::empty();
        run(with_text_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout"))).unwrap();
        assert_eq!(BOARD.text(), None, "not left holding the pasted text");
    }

    #[test]
    fn the_text_comes_back_when_the_keys_fail_too() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        let failed = run(with_text_on_clipboard(&BOARD, "/hideout".into(), async { bail!("keyboard session ended") }));
        assert!(failed.is_err(), "the failure is what's returned");
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }

    #[test]
    fn two_presses_at_once_paste_one_after_the_other() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        let (first, second) = run(async {
            futures_util::join!(
                with_text_on_clipboard(&BOARD, "/hideout".into(), paste_expecting(&BOARD, "/hideout")),
                with_text_on_clipboard(&BOARD, "/exit".into(), paste_expecting(&BOARD, "/exit")),
            )
        });
        first.unwrap();
        second.unwrap();
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }
}

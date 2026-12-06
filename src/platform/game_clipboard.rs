//! The clipboard between us and the game: pasting into it (`game_paste`), where the text goes on
//! the clipboard while the keys paste it and the player's own text comes back after, and reading
//! what it copied. The same on every platform; each brings its clipboard and its keys.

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
/// replacing text there. The last look and `send` happen in the clipboard's turn (`clipboard_turn`),
/// so waiting for a copy can't come between them.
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
    let _turn = TURN.lock().await;
    if focus().await.is_none() {
        bail!("The game isn't in front any more, so nothing was sent to it.");
    }
    send(paste).await
}

/// Whose turn it is with the clipboard.
static TURN: Mutex<()> = Mutex::const_new(());

/// Run `use_clipboard`, a copy from the game, once no copy or paste is using the clipboard. Every
/// press runs on a task of its own, and two at once would clear, read and write it over each
/// other: a paste would take another's text for the player's own and put it back last, a copy
/// would read another's text as the item, and the first copy to finish would end the other check's
/// `copying` state on the overlay.
pub async fn clipboard_turn<T>(use_clipboard: impl Future<Output = T>) -> T {
    let _turn = TURN.lock().await;
    use_clipboard.await
}

/// The text the game copied to `clipboard`, cleared before the copy. Wine and XWayland can take a
/// while to publish it, so it's waited for, up to 1.5 s.
pub async fn copied_text(clipboard: impl TextClipboard) -> Result<String> {
    for _ in 0..30 {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        if let Some(text) = tokio::task::spawn_blocking(move || clipboard.read()).await?
            && !text.trim().is_empty()
        {
            return Ok(text);
        }
    }
    bail!("Nothing was copied. Hover over an item in the game and press the shortcut again.")
}

/// Put `text` on `clipboard`, run `press` (the keys that paste it), give the game time to read it
/// (`game_paste::CLIPBOARD_READ`), and put back what the clipboard held: its text, or nothing (an
/// image the player had copied is lost). A failed restore is logged; what's returned is whether the
/// text was pasted. Run as `focused_paste`'s `send`, in the clipboard's turn.
pub async fn with_text_on_clipboard(clipboard: impl TextClipboard, text: String, press: impl Future<Output = Result<()>>) -> Result<()> {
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

    /// Run `f` on a paused clock, which skips ahead whenever everything is waiting: the waits for
    /// a copy and for the game to read the clipboard take no real time.
    fn run<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap().block_on(f)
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
        let done = run(focused_paste(
            focus_answering(vec![true, true]),
            |_| async { Ok(hideout()) },
            |paste| async {
                *sent.borrow_mut() = Some(paste.text);
                Ok(())
            },
        ));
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
        let done = run(focused_paste(
            focus_answering(vec![true, false]),
            |_| async { Ok(hideout()) },
            |_| async {
                sent.set(true);
                Ok(())
            },
        ));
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
    fn a_copy_published_a_moment_later_is_waited_for() {
        static BOARD: Board = Board::empty();
        let copied = run(async {
            let publish = async {
                tokio::time::sleep(std::time::Duration::from_millis(120)).await;
                BOARD.set(Some("Item Class: Rings"));
            };
            futures_util::join!(copied_text(&BOARD), publish).0
        });
        assert_eq!(copied.unwrap(), "Item Class: Rings");
    }

    #[test]
    fn nothing_copied_says_what_to_do() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("   "));
        let e = run(copied_text(&BOARD)).unwrap_err();
        assert_eq!(e.to_string(), "Nothing was copied. Hover over an item in the game and press the shortcut again.");
    }

    #[test]
    fn two_presses_at_once_paste_one_after_the_other() {
        static BOARD: Board = Board::empty();
        BOARD.set(Some("my build notes"));
        let paste = |line: &'static str| {
            focused_paste(
                focus_answering(vec![true, true]),
                move |_| async move { crate::chat::paste(line) },
                move |Paste { text, .. }| with_text_on_clipboard(&BOARD, text, paste_expecting(&BOARD, line)),
            )
        };
        let (first, second) = run(async { futures_util::join!(paste("/hideout"), paste("/exit")) });
        first.unwrap();
        second.unwrap();
        assert_eq!(BOARD.text().as_deref(), Some("my build notes"));
    }
}

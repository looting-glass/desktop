//! Copies from the game and pastes into it take turns, one key press's at a time: two at once
//! would clear and read the clipboard over each other, and a copy finishing would end the other
//! check's `copying` state on the overlay.

use std::future::Future;

/// Run `send`, a copy or a paste, once no other is running.
pub async fn take<T>(send: impl Future<Output = T>) -> T {
    static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = TURN.lock().await;
    send.await
}

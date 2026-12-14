//! The pause on the desktop's global shortcuts while Settings records a key, so the key being
//! pressed doesn't also run what it's bound to. KDE keeps the pause until someone lifts it, even
//! after we're gone: left on, Alt+Tab and every other global shortcut stay dead for the rest of
//! the session. So one task owns it, sends the requests in the order they were made, and lifts
//! it when the app quits.

use crate::platform::{Desktop, Platform};
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// How long quitting waits for the desktop to lift the pause.
const LIFT_WAIT: Duration = Duration::from_secs(2);

/// The task that owns the pause and what feeds it, from the first request until the app quits.
static OWNER: Mutex<Option<Owner>> = Mutex::new(None);

struct Owner {
    wanted: watch::Sender<bool>,
    task: JoinHandle<()>,
}

/// Pause the desktop's global shortcuts (`on`) or resume them.
pub fn set(on: bool) {
    let mut owner = OWNER.lock().unwrap();
    let owner = owner.get_or_insert_with(|| {
        let (wanted, receiver) = watch::channel(false);
        Owner { wanted, task: crate::rt().spawn(own(receiver, Desktop::block_shortcuts)) }
    });
    owner.wanted.send_replace(on);
}

/// Lift the pause, if there is one, before the app exits. Blocking: call it off the runtime.
pub fn lift() {
    let Some(Owner { wanted, task }) = OWNER.lock().unwrap().take() else {
        return;
    };
    // Closing the channel makes the owner lift the pause and end.
    drop(wanted);
    match crate::rt().block_on(tokio::time::timeout(LIFT_WAIT, task)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => log::error!("the shortcut pause's task failed: {e}"),
        Err(_) => log::warn!("the desktop didn't answer in {LIFT_WAIT:?}; its global shortcuts may still be paused"),
    }
}

/// The change to send the desktop, if any: from the pause we last asked for (`sent`) to the one the
/// settings window wants, or to none once the app is quitting (`wanted` is None), since the desktop
/// keeps a pause after we're gone.
fn change(sent: bool, wanted: Option<bool>) -> Option<bool> {
    let wanted = wanted.unwrap_or(false);
    (sent != wanted).then_some(wanted)
}

/// Bring the desktop's pause to each state `wanted` takes, with `block`, one call at a time, and
/// lift it once `wanted` closes. A request made during a call waits for it; of several made
/// meanwhile only the latest is sent.
async fn own<Blocked: Future<Output = ()>>(mut wanted: watch::Receiver<bool>, block: impl Fn(bool) -> Blocked) {
    let mut sent = false;
    loop {
        let open = wanted.changed().await.is_ok();
        let now = open.then(|| *wanted.borrow_and_update());
        if let Some(on) = change(sent, now) {
            block(on).await;
            sent = on;
        }
        if !open {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// The calls `own` makes while the settings window follows `script`, each call taking 10 ms.
    /// The script ends by dropping its sender, as quitting the app does.
    fn calls(script: impl AsyncFnOnce(watch::Sender<bool>)) -> Vec<bool> {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let made = calls.clone();
        let block = move |on| {
            made.lock().unwrap().push(on);
            tokio::time::sleep(Duration::from_millis(10))
        };
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap();
        runtime.block_on(async {
            let (wanted, receiver) = watch::channel(false);
            let owner = tokio::spawn(own(receiver, block));
            script(wanted).await;
            owner.await.unwrap();
        });
        Arc::into_inner(calls).unwrap().into_inner().unwrap()
    }

    async fn after(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    #[test]
    fn a_change_is_sent() {
        assert_eq!(change(false, Some(true)), Some(true));
        assert_eq!(change(true, Some(false)), Some(false));
    }

    #[test]
    fn the_state_the_desktop_has_is_not_sent_again() {
        assert_eq!(change(false, Some(false)), None);
        assert_eq!(change(true, Some(true)), None);
    }

    #[test]
    fn quitting_lifts_a_pause_and_leaves_no_pause_alone() {
        assert_eq!(change(true, None), Some(false));
        assert_eq!(change(false, None), None);
    }

    #[test]
    fn a_request_made_during_a_call_follows_it() {
        let stop_while_pausing = async |wanted: watch::Sender<bool>| {
            wanted.send_replace(true);
            after(5).await;
            wanted.send_replace(false);
            after(100).await;
        };
        assert_eq!(calls(stop_while_pausing), [true, false]);
    }

    #[test]
    fn requests_that_cancel_out_before_a_call_send_nothing() {
        let start_and_stop = async |wanted: watch::Sender<bool>| {
            wanted.send_replace(true);
            wanted.send_replace(false);
            after(100).await;
        };
        assert!(calls(start_and_stop).is_empty());
    }

    #[test]
    fn quitting_while_recording_lifts_the_pause() {
        let quit_while_recording = async |wanted: watch::Sender<bool>| {
            wanted.send_replace(true);
            after(100).await;
        };
        assert_eq!(calls(quit_while_recording), [true, false]);
    }

    #[test]
    fn quitting_without_a_pause_sends_nothing() {
        assert!(calls(async |_| {}).is_empty());
    }
}

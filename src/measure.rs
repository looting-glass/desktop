//! Dev aid: `LOOTINGGLASS_MEASURE=<item.txt>` measures memory and speed, for #85 and the numbers
//! in the docs. The app runs one fixed sequence on itself: settle, sample memory idle, price
//! check the item, time the overlay's first frame and its first frame with the result, sample
//! with the overlay open, hide it, wait until QML says it's hidden, sample again, then time
//! opening Settings until its first frame. With `LOOTINGGLASS_MEASURE_REPEAT=<n>` it price checks
//! and hides the item n more times before opening Settings and samples once more, to show
//! whether anything grows over a long session. It prints the results as one `measure: {json}`
//! line and exits.
//! `dev/measure.py` runs it and sums it up.

use crate::{Event, send_event};
use serde::Serialize;
use std::sync::{LazyLock, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Time to let memory settle (lazy loading, caches, freed pages) before each sample.
const SETTLE: Duration = Duration::from_secs(3);
/// Longest wait for the overlay to report a frame or hiding, before the run is called failed.
const REPORT_TIMEOUT: Duration = Duration::from_secs(15);

/// When `main` started, for the start-up time.
static STARTED: OnceLock<Instant> = OnceLock::new();

/// What the overlay reports back while being measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Its first frame after a price check made it visible.
    Shown,
    /// Its first frame with the result.
    Result,
    /// It's no longer visible.
    Hidden,
    /// The Settings window's first frame after it was opened.
    Settings,
}

impl Mark {
    pub fn from_name(name: &str) -> Option<Mark> {
        match name {
            "shown" => Some(Mark::Shown),
            "result" => Some(Mark::Result),
            "hidden" => Some(Mark::Hidden),
            "settings" => Some(Mark::Settings),
            _ => None,
        }
    }
}

/// The marks reported since the sequence last cleared them, before its latest action. Kept as a
/// set rather than the latest mark: the result can come in the same frame as the overlay's first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seen {
    shown: bool,
    result: bool,
    hidden: bool,
    settings: bool,
}

impl Seen {
    fn with(mut self, mark: Mark) -> Self {
        match mark {
            Mark::Shown => self.shown = true,
            Mark::Result => self.result = true,
            Mark::Hidden => self.hidden = true,
            Mark::Settings => self.settings = true,
        }
        self
    }

    fn has(self, mark: Mark) -> bool {
        match mark {
            Mark::Shown => self.shown,
            Mark::Result => self.result,
            Mark::Hidden => self.hidden,
            Mark::Settings => self.settings,
        }
    }
}

static SEEN: LazyLock<watch::Sender<Seen>> = LazyLock::new(|| watch::Sender::new(Seen::default()));

/// The item to price check, when this is a measuring run.
pub fn item_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOOTINGGLASS_MEASURE").map(Into::into)
}

/// Note the process start; called first thing in `main`.
pub fn start_clock() {
    let _ = STARTED.set(Instant::now());
}

/// The overlay reached `mark` (from QML through the bridge).
pub fn mark(mark: Mark) {
    SEEN.send_modify(|seen| *seen = seen.with(mark));
}

/// Memory of this process, in kilobytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Memory {
    /// Proportional set size: private memory plus a fair share of shared libraries.
    pub pss_kb: u64,
    /// Memory no other process shares.
    pub private_kb: u64,
}

/// Reads `/proc/<pid>/smaps_rollup` (Linux). None if a field is missing.
pub fn parse_smaps_rollup(text: &str) -> Option<Memory> {
    let field = |name: &str| -> Option<u64> {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
    };
    Some(Memory { pss_kb: field("Pss")?, private_kb: field("Private_Clean")? + field("Private_Dirty")? })
}

/// This process's memory now.
#[cfg(target_os = "linux")]
fn sample() -> Option<Memory> {
    std::fs::read_to_string("/proc/self/smaps_rollup").ok().as_deref().and_then(parse_smaps_rollup)
}

/// Only Linux's memory is read so far; elsewhere only the timings are measured.
#[cfg(not(target_os = "linux"))]
fn sample() -> Option<Memory> {
    None
}

/// One run's results.
#[derive(Debug, Serialize)]
pub struct Report {
    /// From `main` until the app is ready: windows loaded, tray up, desktop integration done.
    pub startup_ms: u128,
    pub idle: Option<Memory>,
    /// From the price check (the item text in hand, as after the game copied it) to the
    /// overlay's first frame.
    pub shown_ms: u128,
    /// From the price check to the first frame with the result.
    pub result_ms: u128,
    pub overlay_open: Option<Memory>,
    pub hidden: Option<Memory>,
    /// From asking for Settings to its first frame.
    pub settings_ms: u128,
    /// Price checks repeated after the first, and memory after the last one (hidden again).
    pub repeats: usize,
    pub after_repeats: Option<Memory>,
}

/// How many more price checks `LOOTINGGLASS_MEASURE_REPEAT` asks for; none when unset or not a
/// number.
pub fn repeats(var: Option<&str>) -> usize {
    var.and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

/// Price check `item` and hide it again, waiting for the overlay at each step.
async fn check_and_hide(item: &str) -> Result<(), String> {
    clear_marks();
    send_event(Event::CheckText(item.to_string()));
    reached(Mark::Result).await?;
    clear_marks();
    send_event(Event::HideOverlay);
    reached(Mark::Hidden).await
}

/// Forget the marks seen so far, before an action whose marks the sequence waits for.
fn clear_marks() {
    SEEN.send_replace(Seen::default());
}

async fn reached(mark: Mark) -> Result<(), String> {
    let mut seen = SEEN.subscribe();
    match tokio::time::timeout(REPORT_TIMEOUT, seen.wait_for(|s| s.has(mark))).await {
        Ok(Ok(_)) => Ok(()),
        _ => Err(format!("no window reported {mark:?} within {REPORT_TIMEOUT:?}")),
    }
}

/// The measuring sequence; prints the report and exits. Called once the app is ready.
pub async fn run(item: String) {
    let startup_ms = STARTED.get().map_or(0, |s| s.elapsed().as_millis());
    let report = async {
        tokio::time::sleep(SETTLE).await;
        let idle = sample();
        clear_marks();
        let checked = Instant::now();
        send_event(Event::CheckText(item.clone()));
        reached(Mark::Shown).await?;
        let shown_ms = checked.elapsed().as_millis();
        reached(Mark::Result).await?;
        let result_ms = checked.elapsed().as_millis();
        tokio::time::sleep(SETTLE).await;
        if SEEN.borrow().has(Mark::Hidden) {
            return Err("the overlay hid by itself before it was measured open".to_string());
        }
        let overlay_open = sample();
        clear_marks();
        send_event(Event::HideOverlay);
        reached(Mark::Hidden).await?;
        tokio::time::sleep(SETTLE).await;
        let hidden = sample();
        // Before Settings opens, so this sample holds only what the checks left behind.
        let repeats = repeats(std::env::var("LOOTINGGLASS_MEASURE_REPEAT").ok().as_deref());
        for _ in 0..repeats {
            check_and_hide(&item).await?;
        }
        let after_repeats = if repeats > 0 {
            tokio::time::sleep(SETTLE).await;
            sample()
        } else {
            None
        };
        clear_marks();
        let opened = Instant::now();
        send_event(Event::OpenSettings);
        reached(Mark::Settings).await?;
        let settings_ms = opened.elapsed().as_millis();
        Ok(Report { startup_ms, idle, shown_ms, result_ms, overlay_open, hidden, settings_ms, repeats, after_repeats })
    };
    let code = match report.await {
        Ok(report) => {
            println!("measure: {}", serde_json::to_string(&report).expect("a report serializes"));
            0
        }
        Err(e) => {
            eprintln!("measure failed: {e}");
            1
        }
    };
    // Exit on the Qt thread: from this one, Qt's timers and windows are torn down from the wrong
    // thread, which can crash on the way out.
    crate::bridge::ui(move |_| std::process::exit(code));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLLUP: &str = "\
55a4c8e2d000-7ffd3b1f6000 ---p 00000000 00:00 0                          [rollup]
Rss:              141220 kB
Pss:               70144 kB
Pss_Dirty:         44012 kB
Shared_Clean:      95520 kB
Shared_Dirty:       1212 kB
Private_Clean:       512 kB
Private_Dirty:     43976 kB
Referenced:       141220 kB
";

    #[test]
    fn reads_pss_and_private_memory() {
        assert_eq!(parse_smaps_rollup(ROLLUP), Some(Memory { pss_kb: 70144, private_kb: 44488 }));
    }

    #[test]
    fn pss_dirty_is_not_pss() {
        let text = ROLLUP.replace("Pss:               70144 kB\n", "");
        assert_eq!(parse_smaps_rollup(&text), None, "only Pss_Dirty left");
    }

    #[test]
    fn marks_by_name() {
        assert_eq!(Mark::from_name("shown"), Some(Mark::Shown));
        assert_eq!(Mark::from_name("hidden"), Some(Mark::Hidden));
        assert_eq!(Mark::from_name("settings"), Some(Mark::Settings));
        assert_eq!(Mark::from_name("open"), None);
    }

    #[test]
    fn repeats_default_to_none() {
        assert_eq!(repeats(Some("25")), 25);
        assert_eq!(repeats(Some(" 3 ")), 3);
        assert_eq!(repeats(Some("lots")), 0);
        assert_eq!(repeats(None), 0);
    }

    #[test]
    fn seen_marks_add_up_until_cleared() {
        let seen = Seen::default().with(Mark::Result).with(Mark::Shown);
        assert!(seen.has(Mark::Shown) && seen.has(Mark::Result));
        assert!(!seen.has(Mark::Hidden));
        assert!(!Seen::default().has(Mark::Shown));
    }
}

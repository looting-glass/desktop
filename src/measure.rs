//! Dev aid: `LOOTINGGLASS_MEASURE=<item.txt>` measures memory and speed, for #85 and the numbers
//! in the docs. The app runs one fixed sequence on itself: settle, sample memory idle, price
//! check the item, time the overlay's first frame and its first frame with the result, sample
//! with the overlay open, hide it, wait until QML says it's hidden, sample again, then time
//! opening Settings and the manual check, each until its first frame. With
//! `LOOTINGGLASS_MEASURE_REPEAT=<n>` it price checks and hides the item n more times before
//! opening them, sampling private memory after each, and fits how fast it grows, to show whether
//! anything piles up over a long session. It prints the results as one `measure: {json}` line and ends the app. `dev/measure.py` runs it
//! and sums it up.
//!
//! Measuring from inside is what makes "hidden" certain: the overlay reports its own frames and
//! its own hiding, rather than a script guessing from outside. A frame is reported when Qt has
//! handed it to the compositor, which shows it on its next refresh.

use crate::{Event, send_event};
use anyhow::{Result, anyhow, bail};
use serde::Serialize;
use std::sync::{LazyLock, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Time to let memory settle (lazy loading, caches, freed pages) before each sample.
const SETTLE: Duration = Duration::from_secs(3);
/// A shorter settle between repeated checks, where the trend over many samples smooths out
/// what a single one misses.
const BRIEF_SETTLE: Duration = Duration::from_millis(300);
/// Repeated checks left out of the trend: the first ones still fill caches (the stat list, the
/// overlay's scene), which isn't growth.
const WARM_UP_CHECKS: usize = 5;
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
    /// The Settings window's first frame after it opened.
    Settings,
    /// The manual check's first frame after it opened.
    Manual,
}

impl Mark {
    pub fn from_name(name: &str) -> Option<Mark> {
        match name {
            "shown" => Some(Mark::Shown),
            "result" => Some(Mark::Result),
            "hidden" => Some(Mark::Hidden),
            "settings" => Some(Mark::Settings),
            "manual" => Some(Mark::Manual),
            _ => None,
        }
    }
}

/// The marks reported since the sequence last cleared them, before its latest action, one bit
/// each. Kept as a set rather than the latest mark: the result can come in the same frame as the
/// overlay's first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Seen(u8);

impl Seen {
    fn bit(mark: Mark) -> u8 {
        1 << mark as u8
    }

    fn with(self, mark: Mark) -> Self {
        Seen(self.0 | Self::bit(mark))
    }

    fn has(self, mark: Mark) -> bool {
        self.0 & Self::bit(mark) != 0
    }
}

static SEEN: LazyLock<watch::Sender<Seen>> = LazyLock::new(|| watch::Sender::new(Seen::default()));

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
struct Memory {
    /// All the memory it uses: on Linux the proportional set size (private memory plus a fair
    /// share of shared libraries), on Windows the working set.
    total_kb: u64,
    /// Memory no other process shares (on Windows, its private bytes).
    private_kb: u64,
}

/// Reads `/proc/<pid>/smaps_rollup` (Linux). None if a field is missing.
#[cfg(any(target_os = "linux", test))]
fn parse_smaps_rollup(text: &str) -> Option<Memory> {
    let field = |name: &str| -> Option<u64> {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
    };
    Some(Memory { total_kb: field("Pss")?, private_kb: field("Private_Clean")? + field("Private_Dirty")? })
}

/// This process's memory now.
#[cfg(target_os = "linux")]
fn sample() -> Option<Memory> {
    std::fs::read_to_string("/proc/self/smaps_rollup").ok().as_deref().and_then(parse_smaps_rollup)
}

/// This process's memory now.
#[cfg(windows)]
fn sample() -> Option<Memory> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    // SAFETY: PROCESS_MEMORY_COUNTERS_EX is plain integers, for which all zeroes is valid.
    let mut counters: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    counters.cb = size;
    // SAFETY: `counters` is a writable PROCESS_MEMORY_COUNTERS_EX of the `size` we pass, which
    // the API accepts in place of the plain struct; GetCurrentProcess returns a pseudo handle
    // that needs no closing.
    let read = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(), size) };
    (read != 0).then(|| Memory { total_kb: counters.WorkingSetSize as u64 / 1024, private_kb: counters.PrivateUsage as u64 / 1024 })
}

/// One run's results.
#[derive(Debug, Serialize)]
struct Report {
    /// From `main` until the app is ready: windows loaded, tray up, desktop integration done.
    startup_ms: u128,
    idle: Option<Memory>,
    /// From the price check (the item text in hand, as after the game copied it) to the
    /// overlay's first frame.
    shown_ms: u128,
    /// From the price check to the first frame with the result.
    result_ms: u128,
    overlay_open: Option<Memory>,
    hidden: Option<Memory>,
    /// From asking for Settings to its first frame.
    settings_ms: u128,
    /// From asking for the manual check to its first frame.
    manual_ms: u128,
    /// Memory after the repeated price checks (hidden again), when there were any.
    after_repeats: Option<Memory>,
    /// How private memory moved over the repeated checks, when every one was sampled.
    growth: Option<Growth>,
}

/// How private memory moved per repeated price check.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct Growth {
    /// Over all the checks after the warm-up.
    all: Trend,
    /// Over the second half of them alone: a leak climbs as fast as before, while a cache that
    /// fills up slows down.
    late: Option<Trend>,
}

/// The growth through `samples` (private kilobytes, one per repeated check, in order), leaving
/// out the warm-up; None when too few are left to fit.
fn growth(samples: &[u64]) -> Option<Growth> {
    let counted = samples.get(WARM_UP_CHECKS..)?;
    Some(Growth { all: trend(counted)?, late: trend(&counted[counted.len() / 2..]) })
}

/// A straight line fitted through memory samples, one per check.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct Trend {
    /// Growth per check, in kilobytes (negative when memory shrinks).
    kb_per_check: f64,
    /// How well the line fits, from 0 (not at all: noise) to 1 (exactly): R².
    fit: f64,
}

/// The least-squares line through `samples` (kilobytes, one per check, in order); None for
/// fewer than three, which say nothing about a trend. A flat series fits a flat line exactly.
fn trend(samples: &[u64]) -> Option<Trend> {
    if samples.len() < 3 {
        return None;
    }
    let n = samples.len() as f64;
    let ys: Vec<f64> = samples.iter().map(|&y| y as f64).collect();
    let mean_x = (n - 1.0) / 2.0;
    let mean_y = ys.iter().sum::<f64>() / n;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (x, y) in ys.iter().enumerate() {
        let (dx, dy) = (x as f64 - mean_x, y - mean_y);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let slope = sxy / sxx;
    let fit = if syy == 0.0 { 1.0 } else { (sxy * sxy) / (sxx * syy) };
    Some(Trend { kb_per_check: slope, fit })
}

/// How many more price checks `LOOTINGGLASS_MEASURE_REPEAT` asks for: none when it's unset.
pub fn repeats(var: Option<&str>) -> Result<usize> {
    match var {
        None => Ok(0),
        Some(n) => n.trim().parse().map_err(|_| anyhow!("LOOTINGGLASS_MEASURE_REPEAT={n:?} isn't a number of checks")),
    }
}

/// Price check `item` and wait for the result; returns the times to the overlay's first frame
/// and to its first frame with the result.
async fn price_check(item: &str) -> Result<(u128, u128)> {
    clear_marks();
    let checked = Instant::now();
    send_event(Event::CheckText(item.to_string()));
    reached(Mark::Shown).await?;
    let shown = checked.elapsed().as_millis();
    reached(Mark::Result).await?;
    Ok((shown, checked.elapsed().as_millis()))
}

/// Open the first listing's item pane, as a click on it does, and give it time to slide out, so
/// the repeated checks measure the pane too. An item without listings has nothing to open.
async fn open_first_listing() {
    crate::bridge::ui(|b| crate::overlay::change(b, |view| view.click_listing(0)));
    tokio::time::sleep(BRIEF_SETTLE).await;
}

/// Hide the overlay and wait until it's hidden.
async fn hide() -> Result<()> {
    clear_marks();
    send_event(Event::HideOverlay);
    reached(Mark::Hidden).await
}

/// Open a window with `event` and time it until it reports `mark`, its first frame.
async fn time_opening(event: Event, mark: Mark) -> Result<u128> {
    clear_marks();
    let opened = Instant::now();
    send_event(event);
    reached(mark).await?;
    Ok(opened.elapsed().as_millis())
}

/// Forget the marks seen so far, before an action whose marks the sequence waits for.
fn clear_marks() {
    SEEN.send_replace(Seen::default());
}

async fn reached(mark: Mark) -> Result<()> {
    let mut seen = SEEN.subscribe();
    match tokio::time::timeout(REPORT_TIMEOUT, seen.wait_for(|s| s.has(mark))).await {
        Ok(Ok(_)) => Ok(()),
        _ => Err(anyhow!("no window reported {mark:?} within {REPORT_TIMEOUT:?}")),
    }
}

/// The measuring sequence on `item`'s text, with `repeats` more price checks; prints the report
/// and ends the app. Called once the app is ready.
pub async fn run(item: String, repeats: usize) {
    let startup_ms = STARTED.get().expect("set first thing in main").elapsed().as_millis();
    let report = async {
        tokio::time::sleep(SETTLE).await;
        let idle = sample();
        let (shown_ms, result_ms) = price_check(&item).await?;
        tokio::time::sleep(SETTLE).await;
        if SEEN.borrow().has(Mark::Hidden) {
            bail!("the overlay hid by itself before it was measured open");
        }
        let overlay_open = sample();
        hide().await?;
        tokio::time::sleep(SETTLE).await;
        let hidden = sample();
        let mut samples = Vec::with_capacity(repeats);
        for _ in 0..repeats {
            price_check(&item).await?;
            open_first_listing().await;
            hide().await?;
            tokio::time::sleep(BRIEF_SETTLE).await;
            samples.push(sample().map(|m| m.private_kb));
        }
        // A missed sample would shift every later one a check earlier, so it means no fit at all.
        let growth = samples.into_iter().collect::<Option<Vec<_>>>().and_then(|s| growth(&s));
        // Before Settings opens, so this sample holds only what the checks left behind.
        let after_repeats = if repeats > 0 {
            tokio::time::sleep(SETTLE).await;
            sample()
        } else {
            None
        };
        let settings_ms = time_opening(Event::OpenSettings, Mark::Settings).await?;
        let manual_ms = time_opening(Event::OpenManual, Mark::Manual).await?;
        anyhow::Ok(Report { startup_ms, idle, shown_ms, result_ms, overlay_open, hidden, settings_ms, manual_ms, after_repeats, growth })
    };
    let code = match report.await {
        Ok(report) => {
            println!("measure: {}", serde_json::to_string(&report).expect("a report serializes"));
            0
        }
        Err(e) => {
            eprintln!("measure failed: {e:#}");
            1
        }
    };
    crate::quit(code);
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
        assert_eq!(parse_smaps_rollup(ROLLUP), Some(Memory { total_kb: 70144, private_kb: 44488 }));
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
        assert_eq!(Mark::from_name("manual"), Some(Mark::Manual));
        assert_eq!(Mark::from_name("open"), None);
    }

    #[test]
    fn a_steady_climb_is_growth_that_fits() {
        let t = trend(&[1000, 1010, 1020, 1030, 1040]).unwrap();
        assert!((t.kb_per_check - 10.0).abs() < 1e-9);
        assert!((t.fit - 1.0).abs() < 1e-9);
    }

    #[test]
    fn noise_has_no_slope_to_speak_of_and_fits_badly() {
        let t = trend(&[1000, 1040, 990, 1035, 995, 1030, 1000]).unwrap();
        assert!(t.kb_per_check.abs() < 2.0, "{t:?}");
        assert!(t.fit < 0.1, "{t:?}");
    }

    #[test]
    fn flat_memory_is_no_growth() {
        assert_eq!(trend(&[500, 500, 500, 500]), Some(Trend { kb_per_check: 0.0, fit: 1.0 }));
    }

    #[test]
    fn growth_leaves_out_the_warm_up() {
        // The warm-up's big jump (cache filling) is left out; the checks after it climb 10 KB each.
        let samples = [100, 500, 900, 950, 990, 1000, 1010, 1020, 1030, 1040, 1050];
        let g = growth(&samples).unwrap();
        assert!((g.all.kb_per_check - 10.0).abs() < 1e-9, "{g:?}");
        assert!((g.late.unwrap().kb_per_check - 10.0).abs() < 1e-9, "{g:?}");
    }

    #[test]
    fn growth_fits_the_later_half_on_its_own() {
        // Climbs, then levels off: the second half is flat, as when a cache reaches its limit.
        let samples = [0, 0, 0, 0, 0, 1000, 1010, 1020, 1030, 1040, 1040, 1040, 1040, 1040];
        let g = growth(&samples).unwrap();
        assert!(g.all.kb_per_check > 0.0, "{g:?}");
        assert_eq!(g.late.unwrap().kb_per_check, 0.0, "{g:?}");
    }

    #[test]
    fn growth_needs_enough_checks_after_the_warm_up() {
        assert_eq!(growth(&[]), None);
        assert_eq!(growth(&[1, 2, 3, 4, 5, 6, 7]), None);
        // Three left: a fit over all of them, but the later half (two) is too short.
        let g = growth(&[1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!(g.late, None);
    }

    #[test]
    fn too_few_samples_say_nothing() {
        assert_eq!(trend(&[]), None);
        assert_eq!(trend(&[1, 2]), None);
    }

    #[test]
    fn the_repeat_count_is_a_number_or_none() {
        assert_eq!(repeats(None).unwrap(), 0);
        assert_eq!(repeats(Some("25")).unwrap(), 25);
        assert_eq!(repeats(Some(" 3 ")).unwrap(), 3);
        assert!(repeats(Some("lots")).is_err(), "a typo fails the run rather than measuring nothing");
    }

    #[test]
    fn seen_marks_add_up_until_cleared() {
        let seen = Seen::default().with(Mark::Result).with(Mark::Shown);
        assert!(seen.has(Mark::Shown) && seen.has(Mark::Result));
        assert!(!seen.has(Mark::Hidden));
        assert!(!Seen::default().has(Mark::Shown));
    }
}

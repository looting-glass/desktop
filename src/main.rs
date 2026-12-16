// Release builds on Windows are GUI apps without a console window; debug builds keep the
// console for log output.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod chat;
mod chat_command_role;
mod chat_command_row;
mod chat_commands_model;
mod check;
mod checked_route_model;
mod checked_step_role;
mod config;
mod detect;
mod dev;
mod devcache;
mod edited_spec;
mod exchange;
mod filter_match;
mod filter_role;
mod filter_row;
mod game_paste;
mod home_folder;
mod http;
mod item;
mod item_pane;
mod item_search_model;
mod item_search_role;
mod links;
mod list_model;
mod listing_role;
mod listings_model;
mod log_file;
mod map_check_ui;
mod mapcheck;
mod market;
mod market_bridge;
mod measure;
mod mock;
mod named_enum;
mod ninja;
mod number;
mod overlay;
mod overlay_lists;
mod overlay_view;
mod pane_mod_role;
mod pane_mods_model;
mod pinned_trade_role;
mod pinned_trades_model;
mod placement;
mod platform;
mod pseudo;
mod ratelimit;
mod renderer;
mod search_filters;
mod shared;
mod shortcut_list;
mod shortcut_pause;
mod shortcut_role;
mod shortcut_rows_model;
mod stash_search;
mod suggest;
mod text_size;
mod theme;
mod trade;
mod update;

use bridge::{apply_config, q, ui};
use config::{Config, Game};
use platform::{Desktop, Platform};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    PriceCheck,
    /// Re-run a search with a spec edited in the overlay, for the check the overlay showed.
    Search(trade::Spec, check::Ticket),
    ToggleGame,
    SetGame(Game),
    OpenSettings,
    /// Settings window on the About page (update notice).
    OpenAbout,
    /// Tray "Check for updates…": About page plus a check.
    CheckUpdates,
    OpenManual,
    /// The currency window: prices, and the best way to trade one currency into another.
    OpenCurrency,
    /// Price check pasted item text (manual check window).
    CheckText(String),
    HideOverlay,
    /// Open the hovered item's wiki/poedb page.
    OpenItemInfo,
    /// Mark a map mod template, from the overlay.
    MarkMapMod(String, mapcheck::MarkLevel),
    /// Send the chat command with this shortcut id to the game (`chat.rs`).
    Chat(String),
    /// Paste the stash search from the deadly marks into the game's open search box.
    PasteStashSearch,
    /// Build the stash search excluding these deadly mods of a game, for Settings → Maps.
    StashSearch(Game, Vec<String>),
    Quit,
}

/// Whether this run keeps the desktop's colours (`theme::Theme::follows_desktop`), and the style
/// that goes with them. Both are set before the first window opens, so they hold until the app
/// restarts.
pub static DESKTOP_COLORS: OnceLock<bool> = OnceLock::new();
pub static STYLE: OnceLock<theme::Style> = OnceLock::new();
static EVENTS: OnceLock<async_channel::Sender<Event>> = OnceLock::new();
pub fn rt() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio runtime"))
}

pub fn send_event(ev: Event) {
    if let Some(tx) = EVENTS.get()
        && let Err(e) = tx.try_send(ev)
    {
        log::warn!("event dropped: {e}");
    }
}

/// How many events may wait to be handled. Each is taken off at once and handled on a task of its
/// own, so the queue only fills when the app is stuck; then key presses are dropped rather than
/// all replayed later, each starting a price check.
const QUEUED_EVENTS: usize = 16;

/// Called once the QML Backend exists: wire up portals, tray and the event loop.
pub fn start_background() {
    let (tx, rx) = async_channel::bounded(QUEUED_EVENTS);
    if EVENTS.set(tx.clone()).is_err() {
        return;
    }
    ratelimit::on_wait(|secs| {
        let secs = i32::try_from(secs).unwrap_or(i32::MAX);
        ui(move |b| b.set_rate_wait(secs));
    });
    ratelimit::on_warning(|text| ui(move |b| b.set_rate_warning(q(text))));
    #[cfg(unix)]
    rt().spawn(quit_on_signals());
    rt().spawn(async move {
        Desktop::init().await;
        let desktop = q(serde_json::to_string(&Desktop::desktop_info().await).unwrap_or_default());
        ui(move |b| b.set_desktop_info(desktop));
        Desktop::spawn_tray(Config::current().game).await;
        if let Some(problem) = Config::take_load_problem()
            && !Desktop::notify("Settings reset to the defaults", &problem, Some(Event::OpenSettings)).await
        {
            // No notification service: the overlay says it instead.
            show_error(problem);
        }
        tokio::spawn(update::run());
        // A dev run leaves the shortcuts to the copy in the tray: two copies can't share them.
        // On KDE the newest copy's portal session gets the keys, and once a dev run exits they
        // stay switched off, so the price check's key goes to the game until the tray's copy
        // restarts.
        if !dev::dev_run() {
            tokio::spawn(async move {
                if let Err(e) = Desktop::run_shortcuts(tx).await {
                    log::error!("{e:#}");
                    show_error(format!("Global shortcuts unavailable: {e:#}"));
                }
            });
        }
        // Dev aid: LOOTINGGLASS_MEASURE=item.txt measures memory and speed (`measure.rs`), now
        // that the app is ready.
        if let Some(text) = dev::item_text(dev::MEASURE) {
            match measure::repeats(std::env::var(dev::MEASURE_REPEAT).ok().as_deref()) {
                Ok(repeats) => {
                    tokio::spawn(measure::run(text, repeats));
                }
                Err(e) => {
                    eprintln!("measure failed: {e:#}");
                    quit(1);
                }
            }
        }
        // Dev aid: LOOTINGGLASS_DEMO=item.txt price-checks that file's text once at startup.
        if let Some(text) = dev::item_text(dev::DEMO) {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            tokio::spawn(check::check_text(text));
        }
        while let Ok(ev) = rx.recv().await {
            tokio::spawn(handle(ev));
        }
    });
}

/// Ctrl+C or a `kill` ends the app the way the tray's Quit does, so it cleans up after itself on
/// the desktop (`shortcut_pause::lift`). A second one ends it at once, should quitting hang.
#[cfg(unix)]
async fn quit_on_signals() {
    use tokio::signal::unix::{SignalKind, signal};
    for kind in [SignalKind::interrupt(), SignalKind::terminate()] {
        match signal(kind) {
            Ok(mut signals) => {
                tokio::spawn(async move {
                    if signals.recv().await.is_some() {
                        quit(0);
                    }
                    if signals.recv().await.is_some() {
                        std::process::exit(1);
                    }
                });
            }
            Err(e) => log::warn!("listening for {kind:?}: {e}"),
        }
    }
}

/// Show `msg`, a problem at start-up, on the overlay.
fn show_error(msg: String) {
    overlay::show(|view| view.fail(msg));
}

async fn handle(ev: Event) {
    match ev {
        Event::PriceCheck => check::price_check().await,
        Event::Search(spec, item) => check::search(item, spec).await,
        Event::ToggleGame => {
            set_game(Config::current().game.other()).await;
        }
        Event::SetGame(g) => {
            set_game(g).await;
        }
        Event::OpenSettings => ui(|b| b.open_settings()),
        Event::OpenAbout => ui(|b| b.open_about()),
        // Tray "Check for updates…": answer with a notification; the About page (where updates
        // are installed) opens on a click, or right away where there are no notifications.
        Event::CheckUpdates => {
            let v = env!("CARGO_PKG_VERSION");
            let shown = match update::check().await {
                update::Checked::UpToDate => {
                    Desktop::notify("Looting Glass is up to date", &format!("You have the latest version, {v}."), None).await
                }
                update::Checked::NotReady(new) => {
                    Desktop::notify(
                        &format!("Looting Glass {new} is on its way"),
                        &format!("You have {v}. Its downloads aren't ready yet; try again in a few minutes."),
                        None,
                    )
                    .await
                }
                update::Checked::Available(new) => {
                    Desktop::notify(
                        &format!("Looting Glass {new} is available"),
                        &format!("You have {v}. Click to see what's new and install it."),
                        Some(Event::OpenAbout),
                    )
                    .await
                }
                update::Checked::Failed(e) => Desktop::notify("Couldn't check for updates", &e, Some(Event::OpenAbout)).await,
            };
            if !shown {
                ui(|b| b.open_about());
            }
        }
        Event::OpenManual => ui(|b| b.open_manual()),
        Event::OpenCurrency => ui(|b| b.open_currency()),
        Event::CheckText(text) => check::check_text(text).await,
        Event::HideOverlay => {
            ui(|b| b.set_overlay_visible(false));
            Desktop::focus_game().await;
        }
        Event::OpenItemInfo => check::open_item_info().await,
        Event::MarkMapMod(template, level) => map_check_ui::mark(&template, level).await,
        Event::StashSearch(game, deadly) => map_check_ui::send_to_settings(game, deadly).await,
        Event::Chat(id) => chat_command(&id).await,
        Event::PasteStashSearch => paste_stash_search().await,
        Event::Quit => quit(0),
    }
}

async fn set_game(g: Game) -> Arc<Config> {
    let cfg = Config::update(|c| c.game = g).await.unwrap_or_else(|e| {
        log::error!("saving config: {e:#}");
        Config::current()
    });
    apply_config(&cfg);
    Desktop::set_tray_game(g).await;
    cfg
}

/// Hotkey: send the chat command `id` (`chat.rs`) to the game, one line for one press.
async fn chat_command(id: &str) {
    let cfg = Config::current();
    let sent = Desktop::paste_into_game(|window| async move {
        // Whether the command is the game's: the game in front, or else the configured one.
        let game = detect::from_window(&window).unwrap_or(cfg.game);
        chat::paste(&chat::line_for(id, game, &cfg.chat.commands)?)
    });
    if let Err(e) = sent.await {
        log::warn!("chat command {id}: {e:#}");
        Desktop::notify("Chat command not sent", &format!("{e:#}"), None).await;
    }
}

/// Hotkey: paste the stash search from the deadly marks of the game in front (or else the
/// configured one) into its open search box, one paste for one press.
async fn paste_stash_search() {
    let cfg = Config::current();
    let pasted = Desktop::paste_into_game(|window| async move {
        let game = detect::from_window(&window).unwrap_or(cfg.game);
        stash_search::paste(&map_check_ui::stash_search_for(game, &cfg).await?)
    });
    if let Err(e) = pasted.await {
        log::warn!("stash search: {e:#}");
        Desktop::notify("Stash search not pasted", &format!("{e:#}"), None).await;
    }
}

/// How Qt is set up before the first window opens, decided in Rust and applied by
/// `lootingglass_qt_main` (cpp/main.cpp has the same struct).
#[repr(C)]
struct QtStart {
    /// The Qt Quick style to set (NUL-terminated), or null to leave the user's
    /// `QT_QUICK_CONTROLS_STYLE` in place.
    quick_style: *const std::ffi::c_char,
    /// Draw with Qt Quick's software renderer rather than the GPU.
    software: bool,
    /// Print Qt's messages, QML's included, on stderr even when it isn't a terminal.
    log_to_stderr: bool,
}

unsafe extern "C" {
    fn lootingglass_qt_main(start: &QtStart) -> i32;
    fn lootingglass_qt_quit(code: i32);
}

/// End the app with exit code `code`: Qt's event loop finishes, windows close and
/// `lootingglass_qt_main` returns, from any thread. (Exiting the process from a tokio thread tore
/// Qt down from the wrong thread and could crash on the way out.)
pub fn quit(code: i32) {
    // SAFETY: `lootingglass_qt_quit` (cpp/main.cpp) takes a plain int and only queues
    // `QCoreApplication::exit` on the Qt thread, which is safe from any thread.
    unsafe { lootingglass_qt_quit(code) }
}

/// Where the running instance keeps its lock and, on Linux, the socket `lootingglass trigger`
/// talks to.
pub fn instance_dir() -> Option<std::path::PathBuf> {
    dirs::state_dir().or_else(dirs::data_local_dir).map(|d| d.join("lootingglass"))
}

/// Holds an exclusive lock on `instance.lock` for the life of the process, so a second copy
/// (autostart plus a manual start, say) exits instead of fighting the first for the hotkey.
/// The OS drops the lock when the process ends, crashes included. Returns false if another
/// copy holds it. Dev runs skip the check.
fn single_instance() -> bool {
    if dev::dev_run() {
        return true;
    }
    let Some(dir) = instance_dir() else {
        return true;
    };
    let _ = std::fs::create_dir_all(&dir);
    let file = match std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("instance.lock")) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("instance lock: {e}");
            return true; // can't tell; don't block start-up
        }
    };
    // After an update the old copy starts the new one and exits; give it a moment to let go.
    let tries = if std::env::var_os("LOOTINGGLASS_RESTARTED").is_some() { 50 } else { 1 };
    for i in 0..tries {
        match file.try_lock() {
            Ok(()) => {
                std::mem::forget(file); // keep the lock until exit
                return true;
            }
            Err(std::fs::TryLockError::WouldBlock) if i + 1 < tries => std::thread::sleep(Duration::from_millis(200)),
            Err(std::fs::TryLockError::WouldBlock) => return false,
            Err(std::fs::TryLockError::Error(e)) => {
                log::warn!("instance lock: {e}");
                return true;
            }
        }
    }
    false
}

fn main() {
    measure::start_clock();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Pipe(Box::new(log_file::Output::hiding(dirs::home_dir().as_deref()))))
        .init();
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("trigger") {
        if let Err(e) = Desktop::trigger(&args.next().unwrap_or_default()) {
            eprintln!("{e:#}");
            std::process::exit(1);
        }
        return;
    }
    if !single_instance() {
        log::info!("Looting Glass is already running; exiting.");
        return;
    }
    // A dev run beside the tray app leaves the player's log alone.
    if !dev::dev_run() {
        log_file::start(&Config::dir());
    }
    // A log attached to a bug report says which version and system it came from.
    log::info!("Looting Glass {} on {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS);
    cxx_qt::init_crate!(cxx_qt_lib);
    cxx_qt::init_qml_module!("dev.lootingglass");
    let desktop_colors = *DESKTOP_COLORS.get_or_init(|| theme::Theme::from_config(&Config::current().appearance).follows_desktop());
    // QT_QUICK_CONTROLS_STYLE beats our choice; LOOTINGGLASS_FUSION previews Fusion with any theme.
    let forced = std::env::var("QT_QUICK_CONTROLS_STYLE")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var_os("LOOTINGGLASS_FUSION").map(|_| "Fusion".to_string()));
    let style = *STYLE.get_or_init(|| theme::Style::choose(cfg!(target_os = "linux"), desktop_colors, forced.as_deref()));
    let user_style = std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_some_and(|s| !s.is_empty());
    let renderer = renderer::Renderer::choose(cfg!(target_os = "linux"), dev::is_set(dev::SNAPSHOT), renderer::Renderer::user_choice());
    log::info!("drawing with {renderer:?}");
    let start = QtStart {
        quick_style: style.to_set(user_style).map_or(std::ptr::null(), std::ffi::CStr::as_ptr),
        software: renderer == renderer::Renderer::Software,
        // A snapshot run says which picture failed through QML; piped, as in CI or a script, Qt
        // would send that to the journal instead, and the run would fail without a word.
        log_to_stderr: dev::is_set(dev::SNAPSHOT),
    };
    // SAFETY: the declaration matches `lootingglass_qt_main` in cpp/main.cpp, which reads the
    // struct (laid out the same on both sides by `repr(C)`) while `start` and its 'static style
    // string are alive. It's called once, from the main thread, before any Qt object exists.
    let code = unsafe { lootingglass_qt_main(&start) };
    shortcut_pause::lift();
    std::process::exit(code);
}

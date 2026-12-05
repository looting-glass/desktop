// Release builds on Windows are GUI apps without a console window; debug builds keep the
// console for log output.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod chat;
mod config;
mod detect;
mod dev;
mod devcache;
mod mock;
mod item;
mod links;
mod exchange;
mod game_paste;
mod map_check_ui;
mod mapcheck;
mod market;
mod market_bridge;
mod measure;
mod ninja;
mod number;
mod placement;
mod platform;
mod pseudo;
mod ratelimit;
mod renderer;
mod shortcut_list;
mod stash_search;
mod suggest;
mod theme;
mod trade;
mod update;

use bridge::{apply_config, q, ui};
use config::{Config, Game};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    PriceCheck,
    /// Re-run a search with a spec edited in the overlay (JSON).
    Search(String),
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
    /// Mark a map mod template "deadly", "annoying" or "" (clear), from the overlay.
    MarkMapMod(String, String),
    /// Send the chat command with this shortcut id to the game (`chat.rs`).
    Chat(String),
    /// Paste the stash search from the deadly marks into the game's open search box.
    PasteStashSearch,
    /// Build the stash search excluding these deadly mods of a game, for Settings → Maps.
    StashSearch(Game, Vec<String>),
    Quit,
}

pub static CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| {
    let mut c = Config::load();
    // Dev aid: LOOTINGGLASS_GAME=poe1|poe2 overrides the game for this run (e.g. for screenshots).
    match std::env::var("LOOTINGGLASS_GAME").as_deref() {
        Ok("poe1") => c.game = Game::Poe1,
        Ok("poe2") => c.game = Game::Poe2,
        _ => {}
    }
    Mutex::new(c)
});
/// Whether this run keeps the desktop's colours (`theme::Theme::follows_desktop`), and the style
/// that goes with them. Both are set before the first window opens, so they hold until the app
/// restarts.
pub static DESKTOP_COLORS: OnceLock<bool> = OnceLock::new();
pub static STYLE: OnceLock<theme::Style> = OnceLock::new();
static EVENTS: OnceLock<async_channel::Sender<Event>> = OnceLock::new();
static CHECK_GEN: AtomicU64 = AtomicU64::new(0);
/// Counts the items checked, so a result for an earlier item (a late poe.ninja answer) is dropped
/// on the Qt thread, where the new item's overlay is set up after the counter moves on.
static ITEM_GEN: AtomicU64 = AtomicU64::new(0);
/// The running price search, and the poe.ninja and bulk exchange lookups. A new check or re-search
/// cancels the old ones: their results would land on the new item's overlay, and requests whose
/// results would be thrown away shouldn't spend the trade site's rate limit (or wait for it).
static SEARCH_TASK: Mutex<Option<tokio::task::AbortHandle>> = Mutex::new(None);
static MARKET_TASK: Mutex<Option<tokio::task::AbortHandle>> = Mutex::new(None);

/// Puts `task` in `slot` (None to just empty it) and cancels the task it replaces.
fn replace_task(slot: &Mutex<Option<tokio::task::AbortHandle>>, task: Option<tokio::task::AbortHandle>) {
    if let Some(old) = std::mem::replace(&mut *slot.lock().unwrap(), task) {
        old.abort();
    }
}

pub fn config() -> Config {
    CONFIG.lock().unwrap().clone()
}

pub fn rt() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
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
    rt().spawn(async move {
        platform::init().await;
        let desktop = q(serde_json::to_string(&platform::desktop_info().await).unwrap_or_default());
        ui(move |b| b.set_desktop_info(desktop));
        platform::spawn_tray(config().game).await;
        if let Some(problem) = Config::take_load_problem()
            && !platform::notify("Settings reset to the defaults", &problem, Some(Event::OpenSettings)).await
        {
            // No notification service: the overlay says it instead.
            show_error(problem);
        }
        tokio::spawn(update::run());
        // Dev aid: LOOTINGGLASS_MEASURE=item.txt measures memory and speed (`measure.rs`), now
        // that the app is ready. It leaves the shortcuts to the copy in the tray.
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
        } else {
            tokio::spawn(async move {
                if let Err(e) = platform::run_shortcuts(tx).await {
                    log::error!("{e:#}");
                    show_error(format!("Global shortcuts unavailable: {e:#}"));
                }
            });
        }
        // Dev aid: LOOTINGGLASS_DEMO=item.txt price-checks that file's text once at startup.
        if let Some(text) = dev::item_text(dev::DEMO) {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            tokio::spawn(check_text(text, None));
        }
        while let Ok(ev) = rx.recv().await {
            tokio::spawn(handle(ev));
        }
    });
}

fn show_error(msg: String) {
    ui(move |mut b| {
        b.as_mut().set_overlay_state(q("error"));
        b.as_mut().set_message(q(msg));
        b.as_mut().set_listings(q("[]"));
        b.as_mut().set_trade_url(q(""));
        b.as_mut().set_suggestion(q(""));
        b.as_mut().set_price_note(q(""));
        b.as_mut().set_overlay_visible(true);
    });
}

/// Show `msg` with no item: there was none to check (nothing copied, or not an item). The previous
/// check's item would read as if the error were about it.
fn show_no_item(msg: String) {
    ui(move |mut b| {
        clear_item(b.as_mut());
        b.as_mut().set_overlay_state(q("error"));
        b.as_mut().set_message(q(msg));
        b.as_mut().set_overlay_visible(true);
    });
}

/// Forget everything the overlay shows about the previous item.
fn clear_item(mut b: std::pin::Pin<&mut bridge::qobject::Backend>) {
    b.as_mut().set_title(q(""));
    b.as_mut().set_ninja(q(""));
    b.as_mut().set_ninja_detail(q(""));
    b.as_mut().set_exchange(q(""));
    b.as_mut().set_map_info(q(""));
    b.as_mut().set_spec(q(""));
    b.as_mut().set_listings(q("[]"));
    b.as_mut().set_trade_url(q(""));
    b.as_mut().set_suggestion(q(""));
    b.as_mut().set_price_note(q(""));
    b.as_mut().set_info_url(q(""));
}

async fn handle(ev: Event) {
    match ev {
        Event::PriceCheck => price_check().await,
        Event::Search(json) => match serde_json::from_str::<trade::Spec>(&json) {
            Ok(spec) => run_search(spec).await,
            Err(e) => log::error!("bad spec from overlay: {e}"),
        },
        Event::ToggleGame => {
            set_game(config().game.other()).await;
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
                    platform::notify("Looting Glass is up to date", &format!("You have the latest version, {v}."), None).await
                }
                update::Checked::NotReady(new) => {
                    platform::notify(
                        &format!("Looting Glass {new} is on its way"),
                        &format!("You have {v}. Its downloads aren't ready yet; try again in a few minutes."),
                        None,
                    )
                    .await
                }
                update::Checked::Available(new) => {
                    platform::notify(
                        &format!("Looting Glass {new} is available"),
                        &format!("You have {v}. Click to see what's new and install it."),
                        Some(Event::OpenAbout),
                    )
                    .await
                }
                update::Checked::Failed(e) => {
                    platform::notify("Couldn't check for updates", &e, Some(Event::OpenAbout)).await
                }
            };
            if !shown {
                ui(|b| b.open_about());
            }
        }
        Event::OpenManual => ui(|b| b.open_manual()),
        Event::OpenCurrency => ui(|b| b.open_currency()),
        Event::CheckText(text) => check_text(text, None).await,
        Event::HideOverlay => {
            ui(|b| b.set_overlay_visible(false));
            platform::focus_game().await;
        }
        Event::OpenItemInfo => open_item_info().await,
        Event::MarkMapMod(template, level) => map_check_ui::mark(&template, &level).await,
        Event::StashSearch(game, deadly) => map_check_ui::send_to_settings(game, deadly).await,
        Event::Chat(id) => chat_command(&id).await,
        Event::PasteStashSearch => paste_stash_search().await,
        Event::Quit => quit(0),
    }
}

async fn set_game(g: Game) -> Config {
    let cfg = Config::update(|c| c.game = g).await.unwrap_or_else(|e| {
        log::error!("saving config: {e:#}");
        config()
    });
    apply_config(&cfg);
    platform::set_tray_game(g).await;
    cfg
}

async fn price_check() {
    // An open overlay stays on screen, saying it's copying, and only lets go of the keyboard: an
    // empty screen for the half second the copy takes reads as a check that hasn't started.
    let copying = Copying::start();
    // Long enough for the compositor to take the keyboard from the overlay (a frame or two).
    tokio::time::sleep(Duration::from_millis(80)).await;
    let copied = platform::copy_item().await;
    drop(copying);
    let copied = match copied {
        Ok(c) => c,
        Err(e) => return show_no_item(format!("{e:#}")),
    };
    check_text(copied.text, copied.window.as_ref()).await;
}

/// The overlay's `copying` state for as long as this lives: cleared however the copy ends, a panic
/// included, so the overlay is never left without the keyboard.
struct Copying;

impl Copying {
    fn start() -> Copying {
        ui(|b| b.set_copying(true));
        Copying
    }
}

impl Drop for Copying {
    fn drop(&mut self) {
        ui(|b| b.set_copying(false));
    }
}

/// Hotkey: send the chat command `id` (`chat.rs`) to the game, one line for one press.
async fn chat_command(id: &str) {
    let cfg = config();
    let sent = platform::paste_into_game(|window| async move {
        // Whether the command is the game's: the game in front, or else the configured one.
        let game = detect::from_window(&window).unwrap_or(cfg.game);
        chat::paste(&chat::line_for(id, game, &cfg.chat.commands)?)
    });
    if let Err(e) = sent.await {
        log::warn!("chat command {id}: {e:#}");
        platform::notify("Chat command not sent", &format!("{e:#}"), None).await;
    }
}

/// Hotkey: paste the stash search from the deadly marks of the game in front (or else the
/// configured one) into its open search box, one paste for one press.
async fn paste_stash_search() {
    let cfg = config();
    let pasted = platform::paste_into_game(|window| async move {
        let game = detect::from_window(&window).unwrap_or(cfg.game);
        stash_search::paste(&map_check_ui::stash_search_for(game).await?)
    });
    if let Err(e) = pasted.await {
        log::warn!("stash search: {e:#}");
        platform::notify("Stash search not pasted", &format!("{e:#}"), None).await;
    }
}

/// Hotkey: copy the hovered item and open its page on the configured site, without a price check.
async fn open_item_info() {
    let copied = match platform::copy_item().await {
        Ok(c) => c,
        Err(e) => return show_no_item(format!("{e:#}")),
    };
    let Some(item) = item::parse(&copied.text) else {
        return show_no_item("The clipboard does not contain a Path of Exile item.".into());
    };
    let cfg = follow_game(copied.window.as_ref(), &item).await;
    let url = q(item_info_url(&item, &cfg).await);
    ui(move |b| b.open_url(url));
}

/// Wiki/poedb page for an item; magic items are resolved to their base type first.
async fn item_info_url(item: &item::Item, cfg: &Config) -> String {
    let base = trade::base_type(item, cfg).await.unwrap_or_else(|| item.base.clone());
    links::url(cfg.game, cfg.links.site, links::page_name(item, &base))
}

/// Switch to the game the window or the item names, when that isn't the current one, and return
/// the config to check with. Otherwise the game picked in Settings (or the tray) stays.
async fn follow_game(window: Option<&platform::GameWindow>, item: &item::Item) -> Config {
    let cfg = config();
    log::debug!("game window {window:?}, item class {:?}", item.class);
    match detect::switch_to(window, item, cfg.game) {
        Some(game) => {
            log::info!("switching to {} (game window {window:?}, item class {:?})", game.short(), item.class);
            set_game(game).await
        }
        None => cfg,
    }
}

/// Parse item text, show the overlay with default filters and run the first search. `window` is
/// the game window it was copied from; pasted or sample text has none.
async fn check_text(text: String, window: Option<&platform::GameWindow>) {
    // Keep the last copied item for troubleshooting parsing/matching problems.
    if let Some(dir) = dirs::state_dir().or_else(dirs::data_local_dir).map(|d| d.join("lootingglass")) {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("last-item.txt"), &text);
    }
    // A new copy: the previous item's search and market prices are no longer wanted.
    let item_gen = ITEM_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    replace_task(&SEARCH_TASK, None);
    replace_task(&MARKET_TASK, None);
    let Some(item) = item::parse(&text) else {
        return show_no_item("The clipboard does not contain a Path of Exile item.".into());
    };
    ratelimit::refresh_warning();
    let cfg = follow_game(window, &item).await;
    let title = q(item.display_name());
    // Maps and waystones: the map check (marked mods) shows above the usual price check.
    let map = q(map_check_ui::show(&item, &text, &cfg));
    if item.rarity.has_market_prices() {
        let task = tokio::spawn(show_market_prices(item.base.clone(), item.stack_size, cfg.clone(), item_gen));
        replace_task(&MARKET_TASK, Some(task.abort_handle()));
    }
    ui(move |mut b| {
        clear_item(b.as_mut());
        b.as_mut().set_title(title);
        b.as_mut().set_map_info(map);
        b.as_mut().set_overlay_state(q("loading"));
        b.as_mut().set_overlay_visible(true);
    });
    let info = q(item_info_url(&item, &cfg).await);
    ui(move |b| b.set_info_url(info));
    let spec = match trade::prepare(&item, &cfg).await {
        Ok(s) => s,
        Err(e) => return show_error(format!("{e:#}")),
    };
    let json = q(serde_json::to_string(&spec).unwrap_or_default());
    ui(move |b| b.set_spec(json));
    run_search(spec).await;
}

/// The poe.ninja average and, next to it, what people ask on the trade site's bulk exchange right
/// now, each shown as it arrives, unless another item was checked meanwhile (`item_gen`).
async fn show_market_prices(name: String, stack: Option<u32>, cfg: Config, item_gen: u64) {
    let (game, league, ua) = (cfg.game, cfg.league(), cfg.user_agent());
    let still_shown = move || ITEM_GEN.load(Ordering::SeqCst) == item_gen;
    let ninja = async {
        if let Some((main, detail)) = ninja::lookup(game, league, &name, stack, &ua).await {
            ui(move |mut b| {
                if still_shown() {
                    b.as_mut().set_ninja(q(main));
                    b.as_mut().set_ninja_detail(q(detail));
                }
            });
        }
    };
    let exchange = async {
        match exchange::lookup(game, league, &cfg.trade.status, &name, &ua).await {
            Ok(Some(ex)) => {
                let json = q(serde_json::to_string(&ex).unwrap_or_default());
                ui(move |b| {
                    if still_shown() {
                        b.set_exchange(json);
                    }
                });
            }
            Ok(None) => {}
            Err(e) => log::warn!("bulk exchange: {e:#}"),
        }
    };
    futures_util::join!(ninja, exchange);
}

async fn run_search(spec: trade::Spec) {
    let generation = CHECK_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    ui(|mut b| {
        b.as_mut().set_overlay_state(q("loading"));
        // The suggestion was for the previous filters.
        b.as_mut().set_suggestion(q(""));
        b.as_mut().set_price_note(q(""));
    });
    let cfg = config();
    let task = tokio::spawn({
        let (spec, cfg) = (spec.clone(), cfg.clone());
        async move { trade::search(&spec, &cfg).await }
    });
    replace_task(&SEARCH_TASK, Some(task.abort_handle()));
    let res = match task.await {
        Ok(res) => res,
        // A newer search or check replaced it.
        Err(e) if e.is_cancelled() => return,
        // A bug in the search: say so instead of loading forever.
        Err(e) => {
            log::error!("search task: {e}");
            Err(anyhow::anyhow!("The search failed unexpectedly."))
        }
    };
    let current = || CHECK_GEN.load(Ordering::SeqCst) == generation;
    if !current() {
        return; // a newer search superseded this one
    }
    match res {
        Ok(mut r) => {
            // One moment for both the faint rows and the suggestion, so they agree; items priced
            // elsewhere (currency, cards, gems) get neither.
            let now = chrono::Utc::now();
            if spec.suggest_price {
                trade::mark_stale(&mut r.listings, now);
            }
            let listings = q(serde_json::to_string(&r.listings).unwrap_or_default());
            let msg = q(format!("Matched: {}", r.total));
            let url = q(r.url);
            ui(move |mut b| {
                b.as_mut().set_listings(listings);
                b.as_mut().set_message(msg);
                b.as_mut().set_trade_url(url);
                b.as_mut().set_overlay_state(q("result"));
            });
            // After the listings are on screen: the exchange rates can take a moment once an hour.
            if spec.suggest_price {
                let suggestion = suggest_price(&r.listings, &spec, &cfg, now).await;
                if current() {
                    let (text, note) = (q(suggestion.text()), q(suggestion.price_note().unwrap_or_default()));
                    ui(move |mut b| {
                        b.as_mut().set_suggestion(text);
                        b.as_mut().set_price_note(note);
                    });
                }
            }
        }
        Err(e) => {
            log::warn!("search failed: {e:#}");
            let msg = q(format!("{e:#}"));
            ui(move |mut b| {
                b.as_mut().set_message(msg);
                b.as_mut().set_overlay_state(q("searchError"));
            });
        }
    }
}

/// What to list the item at, from the listings just fetched, as of `now`. Listings in different
/// currencies are compared at the Currency Exchange's latest hourly rates; without them, only the
/// most common currency counts.
async fn suggest_price(listings: &[trade::Listing], spec: &trade::Spec, cfg: &Config, now: chrono::DateTime<chrono::Utc>) -> suggest::Suggestion {
    let rates = market::listing_rates(spec.game, &spec.league, &cfg.user_agent())
        .await
        .inspect_err(|e| log::warn!("exchange rates for the suggested price: {e:#}"))
        .ok();
    let asking: Vec<suggest::Asking> = listings.iter().filter_map(|l| l.asking.clone()).collect();
    suggest::suggest(&asking, |from, to| rates.as_ref()?.rate(from, to), now)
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
            Err(std::fs::TryLockError::WouldBlock) if i + 1 < tries => {
                std::thread::sleep(Duration::from_millis(200))
            }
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
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("trigger") {
        if let Err(e) = platform::trigger(&args.next().unwrap_or_default()) {
            eprintln!("{e:#}");
            std::process::exit(1);
        }
        return;
    }
    if !single_instance() {
        log::info!("Looting Glass is already running; exiting.");
        return;
    }
    cxx_qt::init_crate!(cxx_qt_lib);
    cxx_qt::init_qml_module!("dev.lootingglass");
    let desktop_colors = *DESKTOP_COLORS.get_or_init(|| theme::Theme::from_config(&config().appearance).follows_desktop());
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
    };
    // SAFETY: the declaration matches `lootingglass_qt_main` in cpp/main.cpp, which reads the
    // struct (laid out the same on both sides by `repr(C)`) while `start` and its 'static style
    // string are alive. It's called once, from the main thread, before any Qt object exists.
    let code = unsafe { lootingglass_qt_main(&start) };
    std::process::exit(code);
}

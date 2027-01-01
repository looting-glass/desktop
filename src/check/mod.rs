//! The price check: copying the hovered item, showing it with its map check and market prices,
//! its first search, and searches with other filters. Several can overlap (each key press runs on
//! a task of its own), so everything a check shows carries the `Ticket` it was started with and
//! reaches the overlay only while that's still the latest (`current.rs`).

mod current;

use crate::bridge::{q, ui};
use crate::config::Config;
use crate::edited_spec::EditedSpec;
use crate::item::{self, Item};
use crate::overlay_view::OverlayView;
use crate::platform::{Copied, Desktop, GameWindow, Platform, clipboard_turn};
use crate::{detect, exchange, links, map_check_ui, market, ninja, overlay, ratelimit, suggest, trade};
pub(crate) use current::Current;
pub use current::Ticket;
use std::future::Future;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Duration;
use tokio::task::{AbortHandle, JoinHandle};

const NOT_AN_ITEM: &str = "The clipboard does not contain a Path of Exile item.";

/// The check on screen, and the tasks fetching for it: its running search, and its poe.ninja and
/// bulk exchange lookups. A new item or search cancels the tasks it replaces: their results would
/// be dropped, and requests whose results are thrown away shouldn't spend the trade site's rate
/// limit (or wait for it).
#[derive(Default)]
struct Checks {
    current: Current,
    search_task: Option<AbortHandle>,
    market_task: Option<AbortHandle>,
}

fn checks() -> MutexGuard<'static, Checks> {
    static CHECKS: LazyLock<Mutex<Checks>> = LazyLock::new(Mutex::default);
    CHECKS.lock().unwrap()
}

/// Put `task` in `slot` and cancel the task it replaces.
fn replace_task(slot: &mut Option<AbortHandle>, task: Option<AbortHandle>) {
    if let Some(old) = std::mem::replace(slot, task) {
        old.abort();
    }
}

/// A new item on the overlay: what was started for the one before is no longer wanted.
fn start_item() -> Ticket {
    let mut checks = checks();
    replace_task(&mut checks.search_task, None);
    replace_task(&mut checks.market_task, None);
    checks.current.new_item()
}

/// A new map check view for `item` (its marks changed), or none when a newer item has started.
pub fn new_map_view(item: Ticket) -> Option<Ticket> {
    checks().current.new_map_view(item)
}

fn admits(ticket: Ticket) -> bool {
    checks().current.admits(ticket)
}

/// Change the overlay's view while `ticket` is current. That's checked on the Qt thread, where a
/// newer check's view is set, so it can't slip in between.
pub fn update_if(ticket: Ticket, change: impl FnOnce(&mut OverlayView) + Send + 'static) {
    overlay::update_if(move || admits(ticket), change);
}

/// `update_if`, and open the overlay.
fn show_if(ticket: Ticket, change: impl FnOnce(&mut OverlayView) + Send + 'static) {
    overlay::show_if(move || admits(ticket), change);
}

/// Show `msg` with no item: there was none to check (nothing copied, or not an item). The previous
/// check's item would read as if the error were about it.
fn show_no_item(item: Ticket, msg: String) {
    log::warn!("no item to check: {msg}");
    show_if(item, |view| *view = OverlayView::no_item(msg));
}

/// Hotkey: copy the hovered item and price check it.
pub async fn price_check() {
    let item = start_item();
    let copied = clipboard_turn(async {
        // Pressed again while waiting for the turn: that press's copy is the one wanted, and the
        // game needn't get this one's keys.
        if !admits(item) {
            log::info!("price check: a newer press took over before the copy");
            return None;
        }
        // An open overlay stays on screen, saying it's copying, and only lets go of the keyboard:
        // an empty screen for the half second the copy takes reads as a check that hasn't started.
        let _copying = Copying::start();
        // Long enough for the compositor to take the keyboard from the overlay (a frame or two).
        tokio::time::sleep(Duration::from_millis(80)).await;
        Some(Desktop::copy_item().await)
    })
    .await;
    match copied {
        Some(Ok(Copied { text, window })) => check_item(item, text, window.as_ref()).await,
        Some(Err(e)) => show_no_item(item, format!("{e:#}")),
        None => {}
    }
}

/// Price check pasted or sample item text.
pub async fn check_text(text: String) {
    check_item(start_item(), text, None).await;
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

/// Hotkey: copy the hovered item and open its page on the configured site, without a price check.
/// The overlay is left alone unless the copy fails; then the error replaces the check it showed.
pub async fn open_item_info() {
    let copied = match clipboard_turn(Desktop::copy_item()).await {
        Ok(c) => c,
        Err(e) => return show_no_item(start_item(), format!("{e:#}")),
    };
    let Some(item) = item::parse(&copied.text) else {
        return show_no_item(start_item(), NOT_AN_ITEM.into());
    };
    let cfg = follow_game(copied.window.as_ref(), &item).await;
    let url = q(item_info_url(&item, &cfg).await);
    ui(move |b| b.open_url(url));
}

/// Wiki/poedb page for an item; magic items are resolved to their base type first.
async fn item_info_url(item: &Item, cfg: &Config) -> String {
    let base = trade::base_type(item, cfg).await.unwrap_or_else(|| item.base.clone());
    links::url(cfg.game, cfg.links.site, links::page_name(item, &base))
}

/// Switch to the game the window or the item names, when that isn't the current one, and return
/// the config to check with. Otherwise the game picked in Settings (or the tray) stays.
async fn follow_game(window: Option<&GameWindow>, item: &Item) -> Arc<Config> {
    let cfg = Config::current();
    log::debug!("game window {window:?}, item class {:?}", item.class);
    match detect::switch_to(window, item, cfg.game) {
        Some(game) => {
            log::info!("switching to {} (game window {window:?}, item class {:?})", game.short(), item.class);
            crate::set_game(game).await
        }
        None => cfg,
    }
}

/// Parse item text, show the overlay with default filters and run the first search (unless
/// `trade.auto_search` leaves it to Search), all for `ticket`. `window` is the game window it was
/// copied from; pasted or sample text has none.
async fn check_item(ticket: Ticket, text: String, window: Option<&GameWindow>) {
    keep_last_item(&text);
    let Some(item) = item::parse(&text) else {
        return show_no_item(ticket, NOT_AN_ITEM.into());
    };
    log::info!("price check: {:?} {}", item.rarity, item.class);
    ratelimit::refresh_warning();
    let cfg = follow_game(window, &item).await;
    // Another check may have started meanwhile; then this one has nothing more to fetch.
    if !admits(ticket) {
        log::info!("price check: a newer one took over");
        return;
    }
    let Some(map_view) = new_map_view(ticket) else { return };
    let title = item.display_name();
    // Maps and waystones: the map check (marked mods) shows above the usual price check.
    let map = map_check_ui::show(&item, &text, &cfg, map_view);
    if item.rarity.has_market_prices() {
        start_market_prices(ticket, show_market_prices(item.base.clone(), item.stack_size, cfg.clone(), ticket));
    }
    show_if(ticket, move |view| *view = OverlayView { check: Some(ticket), ..OverlayView::checking(title, map) });
    let info_url = item_info_url(&item, &cfg).await;
    update_if(ticket, |view| view.info_url = info_url);
    let spec = match trade::prepare(&item, &cfg).await {
        Ok(s) => s,
        Err(e) => {
            let msg = format!("{e:#}");
            log::warn!("price check: {msg}");
            return show_if(ticket, move |view| view.fail(msg));
        }
    };
    if searches_at_once(cfg.trade.auto_search, crate::dev::waits_for_listings()) {
        let shown = EditedSpec::new(spec.clone());
        update_if(ticket, |view| view.spec = Some(shown));
        run_search(ticket, spec).await;
    } else {
        update_if(ticket, |view| view.filters_ready(EditedSpec::new(spec)));
    }
}

/// Whether a check searches as soon as its filters are made: as `auto_search` says, except in a
/// run that `waits_for_listings` (a snapshot or a measurement), which would otherwise wait forever.
fn searches_at_once(auto_search: bool, waits_for_listings: bool) -> bool {
    auto_search || waits_for_listings
}

/// Keep the last item checked in `last-item.txt`, for troubleshooting parsing and matching
/// problems. Written off the async runtime; a failure only costs that.
fn keep_last_item(text: &str) {
    let Some(dir) = crate::instance_dir() else { return };
    let text = text.to_string();
    tokio::task::spawn_blocking(move || {
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join("last-item.txt"), text)) {
            log::debug!("keeping the last item: {e}");
        }
    });
}

/// Run `lookups`, the market prices for `item`, unless a newer item has started.
fn start_market_prices(item: Ticket, lookups: impl Future<Output = ()> + Send + 'static) {
    let mut checks = checks();
    if checks.current.admits(item) {
        let task = tokio::spawn(lookups);
        replace_task(&mut checks.market_task, Some(task.abort_handle()));
    }
}

/// The poe.ninja average and, next to it, what people ask on the trade site's bulk exchange right
/// now, each shown as it arrives, while `item` is the latest.
async fn show_market_prices(name: String, stack: Option<u32>, cfg: Arc<Config>, item: Ticket) {
    let (game, league, ua) = (cfg.game, cfg.league(), cfg.user_agent());
    let ninja = async {
        if let Some((main, detail)) = ninja::lookup(game, league, &name, stack, &ua).await {
            update_if(item, move |view| (view.ninja, view.ninja_detail) = (main, detail));
        }
    };
    let exchange = async {
        match exchange::lookup(game, league, cfg.trade.status, &name, &ua).await {
            Ok(Some(ex)) => {
                update_if(item, move |view| view.exchange = Some(ex));
            }
            Ok(None) => {}
            Err(e) => log::warn!("bulk exchange: {e:#}"),
        }
    };
    futures_util::join!(ninja, exchange);
}

/// Search again with a spec edited in the overlay, for the check `item` it showed.
pub async fn search(item: Ticket, spec: trade::Spec) {
    run_search(item, spec).await;
}

/// Run `search`, replacing the search before, unless a newer item has started: it would cancel
/// that item's search. The two happen under one lock, so a newer check can't start between.
fn start_search(
    item: Ticket,
    search: impl Future<Output = anyhow::Result<trade::PriceResult>> + Send + 'static,
) -> Option<(Ticket, JoinHandle<anyhow::Result<trade::PriceResult>>)> {
    let mut checks = checks();
    let ticket = checks.current.new_search(item)?;
    let task = tokio::spawn(search);
    replace_task(&mut checks.search_task, Some(task.abort_handle()));
    Some((ticket, task))
}

async fn run_search(item: Ticket, spec: trade::Spec) {
    let cfg = Config::current();
    let search = {
        let (spec, cfg) = (spec.clone(), cfg.clone());
        async move { trade::search(&spec, &cfg).await }
    };
    let Some((ticket, task)) = start_search(item, search) else { return };
    update_if(ticket, OverlayView::start_search);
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
    match res {
        Ok(mut r) => {
            // One moment for both the faint rows and the suggestion, so they agree; items priced
            // elsewhere (currency, cards, gems) get neither.
            let now = chrono::Utc::now();
            if spec.suggest_price {
                trade::mark_stale(&mut r.listings, spec.status, now);
            }
            let asking: Vec<suggest::Asking> = r.listings.iter().filter_map(|l| l.asking.clone()).collect();
            let (listings, total, url) = (r.listings, r.total, r.url);
            update_if(ticket, move |view| view.found(listings, total, url));
            // After the listings are on screen: the exchange rates can take a moment once an hour.
            if spec.suggest_price {
                let suggestion = suggest_price(&asking, &spec, &cfg, now).await;
                let text = suggestion.text();
                update_if(ticket, |view| view.suggestion = text);
            }
        }
        Err(e) => {
            log::warn!("search failed: {e:#}");
            let msg = format!("{e:#}");
            update_if(ticket, |view| view.fail_search(msg));
        }
    }
}

/// What to list the item at, from what the listings just fetched ask, as of `now`. Listings in
/// different currencies are compared at the Currency Exchange's latest hourly rates; without them,
/// only the most common currency counts.
async fn suggest_price(
    asking: &[suggest::Asking],
    spec: &trade::Spec,
    cfg: &Config,
    now: chrono::DateTime<chrono::Utc>,
) -> suggest::Suggestion {
    let rates = market::listing_rates(spec.game, &spec.league, &cfg.user_agent())
        .await
        .inspect_err(|e| log::warn!("exchange rates for the suggested price: {e:#}"))
        .ok();
    suggest::suggest(asking, spec.status, |from, to| rates.as_ref()?.rate(from, to), now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_searches_at_once_unless_the_player_turned_it_off() {
        assert!(searches_at_once(true, false), "the default");
        assert!(!searches_at_once(false, false), "filters first, Search sends them");
    }

    #[test]
    fn a_run_that_waits_for_listings_searches_whatever_the_setting() {
        // A snapshot or measuring run with the player's config would wait for listings forever.
        assert!(searches_at_once(false, true));
    }
}

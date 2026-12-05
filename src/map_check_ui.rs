//! Showing the map check: its view in the overlay, the marks clicked there, and the stash search
//! for the overlay and Settings → Maps. The decisions are `mapcheck`'s and `stash_search`'s. The
//! stash search is built off the price check's path, since it looks through every mod's text.

use crate::bridge::{q, ui};
use crate::config::{Config, Game, MapMarks};
use crate::item::{self, Item};
use crate::stash_search::{self, HOW_TO, StashSearch};
use crate::{CONFIG, mapcheck, trade};
use anyhow::Result;
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// The map the overlay shows the map check for: its game and item text, re-shown when a mod is
/// marked. A mark goes into that game's marks, even if the game has switched since (`detect`).
static SHOWN: Mutex<Option<(Game, String)>> = Mutex::new(None);
/// Counts what the overlay was asked to show, so a stash search built for an older map or older
/// marks doesn't replace a newer view.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// The map check as the overlay shows it.
#[derive(Serialize)]
struct MapCheck {
    #[serde(flatten)]
    view: mapcheck::MapView,
    /// The stash search from the deadly marks; `None` while it's being built.
    search: Option<SearchView>,
}

/// A stash search as the windows show it.
#[derive(Serialize)]
struct SearchView {
    text: String,
    /// What to do with it once copied (`stash_search::HOW_TO`).
    how_to: &'static str,
    notice: String,
    /// The notice is a warning: the search leaves deadly mods out, or couldn't be built.
    warn: bool,
}

impl SearchView {
    fn of(search: Result<StashSearch>) -> SearchView {
        match search {
            Ok(search) => SearchView { notice: search.notice(), warn: !search.left_out.is_empty(), text: search.text, how_to: HOW_TO },
            Err(e) => SearchView {
                text: String::new(),
                how_to: HOW_TO,
                notice: format!("Couldn't build the stash search: {e:#}"),
                warn: true,
            },
        }
    }
}

/// The map check for a price check on `item` (whose text is `text`), as JSON for the overlay, or
/// empty when it gets none. Its stash search follows once it's built.
pub fn show(item: &Item, text: &str, cfg: &Config) -> String {
    show_for(cfg.game, item, text, cfg)
}

/// `show`, with `game`'s marks.
fn show_for(game: Game, item: &Item, text: &str, cfg: &Config) -> String {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    if !(item.is_map() && cfg.map_check.enabled) {
        *SHOWN.lock().unwrap() = None;
        return String::new();
    }
    *SHOWN.lock().unwrap() = Some((game, text.to_string()));
    let marks = cfg.game_cfg(game).map_check.clone();
    // Usually the marks haven't changed since the last map, and the search comes with the view.
    if let Some(search) = already_built(game, &marks.deadly) {
        return view_json(item, &marks, Some(SearchView::of(Ok(search))));
    }
    tokio::spawn(fill_in_search(item.clone(), marks.clone(), game, cfg.user_agent(), generation));
    view_json(item, &marks, None)
}

fn view_json(item: &Item, marks: &MapMarks, search: Option<SearchView>) -> String {
    serde_json::to_string(&MapCheck { view: mapcheck::view(item, marks), search }).unwrap_or_default()
}

async fn fill_in_search(item: Item, marks: MapMarks, game: Game, ua: String, generation: u64) {
    let search = SearchView::of(build(game, marks.deadly.clone(), &ua).await);
    let json = q(view_json(&item, &marks, Some(search)));
    // Compared on the Qt thread, where views are set, so a newer one can't slip in between.
    ui(move |b| {
        if GENERATION.load(Ordering::SeqCst) == generation {
            b.set_map_info(json);
        }
    });
}

/// Mark a mod of the shown map "deadly", "annoying" or "" (clear), in the shown map's game, and
/// show the map again with it.
pub async fn mark(template: &str, level: &str) {
    let Some((game, text)) = SHOWN.lock().unwrap().clone() else { return };
    let cfg = {
        let mut c = CONFIG.lock().unwrap();
        mapcheck::mark(&mut c.game_cfg_mut(game).map_check, template, level);
        if let Err(e) = c.save() {
            log::error!("saving config: {e}");
        }
        c.clone()
    };
    if let Some(item) = item::parse(&text) {
        let json = q(show_for(game, &item, &text, &cfg));
        ui(move |b| b.set_map_info(json));
    }
}

/// The stash search excluding the deadly mods marked for `game`, for the paste shortcut.
pub async fn stash_search_for(game: Game) -> Result<StashSearch> {
    let cfg = crate::config();
    build(game, cfg.game_cfg(game).map_check.deadly.clone(), &cfg.user_agent()).await
}

/// Build the stash search excluding `game`'s `deadly` mods, for Settings → Maps.
pub async fn send_to_settings(game: Game, deadly: Vec<String>) {
    let ua = crate::config().user_agent();
    let json = q(serde_json::to_string(&SearchView::of(build(game, deadly, &ua).await)).unwrap_or_default());
    ui(move |b| b.stash_search_ready(json));
}

/// The last stash search built, for the game and deadly mods it was built for.
static LAST_BUILT: Mutex<Option<(Game, Vec<String>, StashSearch)>> = Mutex::new(None);

/// The stash search excluding `deadly`, when it's known without looking through the mod texts:
/// there are none, or they're the last search's.
fn already_built(game: Game, deadly: &[String]) -> Option<StashSearch> {
    if deadly.is_empty() {
        return Some(StashSearch::none());
    }
    match &*LAST_BUILT.lock().unwrap() {
        Some((g, d, search)) if *g == game && d == deadly => Some(search.clone()),
        _ => None,
    }
}

/// The stash search excluding `deadly`, kept until they change.
async fn build(game: Game, deadly: Vec<String>, ua: &str) -> Result<StashSearch> {
    if let Some(search) = already_built(game, &deadly) {
        return Ok(search);
    }
    let (mods, bases) = (trade::mod_texts(game, ua).await?, trade::base_types(game, ua).await?);
    let search = tokio::task::spawn_blocking({
        let deadly = deadly.clone();
        move || stash_search::stash_search(&deadly, &mods, &bases, stash_search::limit(game))
    })
    .await?;
    *LAST_BUILT.lock().unwrap() = Some((game, deadly, search.clone()));
    Ok(search)
}

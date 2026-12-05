//! Showing the map check: its view in the overlay, the marks clicked there, and the stash search
//! for the overlay and Settings → Maps. The decisions are `mapcheck`'s and `stash_search`'s. The
//! stash search is built off the price check's path, since it looks through every mod's text.

use crate::bridge::{q, ui};
use crate::config::{Config, Game, MapMarks};
use crate::check::{self, Ticket};
use crate::item::{self, Item};
use crate::stash_search::{self, StashSearch};
use crate::mapcheck::{self, MapCheck, MarkLevel, SearchView};
use crate::trade;
use anyhow::Result;
use std::sync::Mutex;

/// The map the overlay shows the map check for: its game, item text and check, re-shown when a mod
/// is marked. A mark goes into that game's marks, even if the game has switched since (`detect`).
static SHOWN: Mutex<Option<(Game, String, Ticket)>> = Mutex::new(None);

/// The map check for a price check on `item` (whose text is `text`), or none for an item that gets
/// none. Its stash search follows once it's built, for the map check `view`.
pub fn show(item: &Item, text: &str, cfg: &Config, view: Ticket) -> Option<MapCheck> {
    show_for(cfg.game, item, text, cfg, view)
}

/// `show`, with `game`'s marks.
fn show_for(game: Game, item: &Item, text: &str, cfg: &Config, view: Ticket) -> Option<MapCheck> {
    if !(item.is_map() && cfg.map_check.enabled) {
        *SHOWN.lock().unwrap() = None;
        return None;
    }
    *SHOWN.lock().unwrap() = Some((game, text.to_string(), view.item()));
    let marks = cfg.game_cfg(game).map_check.clone();
    // Usually the marks haven't changed since the last map, and the search comes with the view.
    if let Some(search) = reuse_last(game, &marks.deadly) {
        return Some(MapCheck::new(item, &marks, Some(SearchView::of(Ok(search)))));
    }
    tokio::spawn(fill_in_search(item.clone(), marks.clone(), game, cfg.user_agent(), view));
    Some(MapCheck::new(item, &marks, None))
}

/// Fill in the stash search for `view`, unless the map or its marks have changed since.
async fn fill_in_search(item: Item, marks: MapMarks, game: Game, ua: String, view: Ticket) {
    let search = SearchView::of(build(game, marks.deadly.clone(), &ua).await);
    let shown = MapCheck::new(&item, &marks, Some(search));
    check::update_if(view, move |overlay| overlay.map_info = Some(shown));
}

/// Mark a mod of the shown map, in the shown map's game, and show the map again with it while it's
/// still shown.
pub async fn mark(template: &str, level: MarkLevel) {
    let Some((game, text, shown)) = SHOWN.lock().unwrap().clone() else { return };
    let cfg = Config::update(|c| mapcheck::mark(&mut c.game_cfg_mut(game).map_check, template, level)).await.unwrap_or_else(|e| {
        log::error!("saving the mark: {e:#}");
        Config::current()
    });
    if let (Some(view), Some(item)) = (check::new_map_view(shown), item::parse(&text)) {
        let shown = show_for(game, &item, &text, &cfg, view);
        check::update_if(view, |overlay| overlay.map_info = shown);
    }
}

/// The stash search excluding the deadly mods marked for `game` in `cfg`, for the paste shortcut.
pub async fn stash_search_for(game: Game, cfg: &Config) -> Result<StashSearch> {
    build(game, cfg.game_cfg(game).map_check.deadly.clone(), &cfg.user_agent()).await
}

/// Build the stash search excluding `game`'s `deadly` mods, for Settings → Maps.
pub async fn send_to_settings(game: Game, deadly: Vec<String>) {
    let ua = Config::current().user_agent();
    let json = q(serde_json::to_string(&SearchView::of(build(game, deadly, &ua).await)).unwrap_or_default());
    ui(move |b| b.stash_search_ready(json));
}

/// A stash search, with the game and deadly mods it was built for.
type Built = (Game, Vec<String>, StashSearch);

/// The last stash search built.
static LAST_BUILT: Mutex<Option<Built>> = Mutex::new(None);

/// The stash search excluding `game`'s `deadly` mods, when it's known without looking through the
/// mod texts: there are none, or they're the ones `last` was built for, in the same game.
fn already_built(last: Option<&Built>, game: Game, deadly: &[String]) -> Option<StashSearch> {
    if deadly.is_empty() {
        return Some(StashSearch::none());
    }
    match last {
        Some((g, d, search)) if *g == game && d == deadly => Some(search.clone()),
        _ => None,
    }
}

/// `already_built`, against the last search built.
fn reuse_last(game: Game, deadly: &[String]) -> Option<StashSearch> {
    already_built(LAST_BUILT.lock().unwrap().as_ref(), game, deadly)
}

/// The stash search excluding `deadly`, kept until they change.
async fn build(game: Game, deadly: Vec<String>, ua: &str) -> Result<StashSearch> {
    if let Some(search) = reuse_last(game, &deadly) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn search(text: &str, left_out: &[&str]) -> StashSearch {
        StashSearch { text: text.into(), left_out: left_out.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn a_search_is_reused_only_for_the_same_game_and_marks() {
        let deadly = vec!["Players are Cursed with Temporal Chains".to_string()];
        let last = (Game::Poe1, deadly.clone(), search("\"!emp\"", &[]));
        assert_eq!(already_built(Some(&last), Game::Poe1, &deadly).map(|s| s.text), Some("\"!emp\"".into()));
        assert!(already_built(Some(&last), Game::Poe2, &deadly).is_none(), "another game's mod texts");
        assert!(already_built(Some(&last), Game::Poe1, &["#% more Monster Life".to_string()]).is_none(), "other marks");
        assert!(already_built(None, Game::Poe1, &deadly).is_none(), "nothing built yet");
        assert_eq!(already_built(None, Game::Poe2, &[]).map(|s| s.text), Some(String::new()), "no marks: nothing to search for");
    }
}

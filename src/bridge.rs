//! Qt/QML bridge: a single `Backend` singleton the QML views bind to.
//! All logic runs on the tokio runtime; UI updates are queued onto the Qt thread.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qpointf.h");
        type QPointF = cxx_qt_lib::QPointF;
        include!("cxx-qt-lib/qsizef.h");
        type QSizeF = cxx_qt_lib::QSizeF;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, overlay_visible)]
        /// The game is copying the hovered item for a price check: the overlay stays on screen but
        /// leaves the keyboard to the game, which Ctrl+C has to reach.
        #[qproperty(bool, copying)]
        #[qproperty(QString, overlay_state)]
        /// Seconds left of a trade rate-limit wait, shown in the loading row; 0 when not waiting.
        #[qproperty(i32, rate_wait)]
        /// Near-limit warning for the overlay footer ("2 searches left …"), or empty.
        #[qproperty(QString, rate_warning)]
        #[qproperty(QString, title)]
        #[qproperty(QString, message)]
        /// The price check shown, as a number that changes with each new item; 0 for none.
        #[qproperty(i32, check)]
        #[qproperty(QString, spec)]
        /// The spec was edited since the listings shown were found.
        #[qproperty(bool, edited)]
        #[qproperty(QString, ninja)]
        #[qproperty(QString, ninja_detail)]
        #[qproperty(QString, exchange)]
        #[qproperty(QString, map_info)]
        /// The listing open in the item pane, by its row; -1 for none.
        #[qproperty(i32, open_listing)]
        /// The open listing's item above its mods (`ItemPane`), as JSON; empty for none.
        #[qproperty(QString, item_pane)]
        #[qproperty(i32, overlay_max_height)]
        #[qproperty(QString, snapshot_dir)]
        #[qproperty(QString, demo_text)]
        /// A `LOOTINGGLASS_MEASURE` run: the overlay reports its frames and hiding.
        #[qproperty(bool, measuring)]
        #[qproperty(QString, trade_url)]
        #[qproperty(QString, suggestion)]
        #[qproperty(QString, info_url)]
        #[qproperty(QString, info_label)]
        #[qproperty(QString, game_label)]
        #[qproperty(QString, desktop_info)]
        #[qproperty(QString, shortcut_error)]
        #[qproperty(QString, shortcut_check)]
        #[qproperty(QString, leagues)]
        /// The monitor the overlay opens on (`OverlayConfig::screen`); empty = the game's.
        #[qproperty(QString, overlay_screen)]
        #[qproperty(i32, side)]
        #[qproperty(i32, overlay_width)]
        #[qproperty(i32, margin_top)]
        #[qproperty(i32, margin_side)]
        #[qproperty(bool, pinned)]
        #[qproperty(QString, version)]
        #[qproperty(QString, update_version)]
        #[qproperty(QString, update_url)]
        #[qproperty(QString, update_notes)]
        #[qproperty(QString, update_mode)]
        #[qproperty(QString, update_status)]
        #[qproperty(bool, update_busy)]
        #[qproperty(bool, update_ready)]
        #[qproperty(QString, last_checked)]
        /// The theme's colours as JSON (`theme::Looks`).
        #[qproperty(QString, theme_looks)]
        /// The windows use KDE's Breeze style, not Fusion (`theme::Style`); fixed at start.
        #[qproperty(bool, breeze_style)]
        /// The desktop's font is multiplied by this (`TextSize::scale`), in every window.
        #[qproperty(f64, text_scale)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn config_json(self: &Backend) -> QString;
        #[qinvokable]
        fn config_path(self: &Backend) -> QString;
        /// The folder of the log file, as a `file://` URL to open (`log_file::folder_url`).
        #[qinvokable]
        fn log_folder_url(self: &Backend) -> QString;
        #[qinvokable]
        fn save_config(self: Pin<&mut Backend>, json: &QString) -> QString;
        #[qinvokable]
        fn theme_preview(self: &Backend, appearance_json: &QString) -> QString;
        /// The windows a click on the tray icon can open, as JSON (`tray_click::choices`).
        #[qinvokable]
        fn tray_clicks(self: &Backend) -> QString;
        #[qinvokable]
        fn theme_code(self: &Backend, background: &QString, accent: &QString, selection_bar: &QString) -> QString;
        #[qinvokable]
        fn configure_shortcuts(self: &Backend);
        #[qinvokable]
        fn refresh_shortcuts(self: &Backend);
        /// Bind shortcuts to keys: a JSON object of Qt key combinations (0 = none) by id.
        #[qinvokable]
        fn bind_shortcuts(self: &Backend, keys: &QString);
        /// Keep the shortcuts' binds in a file at `path`, which the desktop's config sources.
        #[qinvokable]
        fn use_shortcut_file(self: &Backend, path: &QString);
        #[qinvokable]
        fn check_shortcut(self: &Backend, id: &QString, key: i32);
        #[qinvokable]
        fn block_shortcuts(self: &Backend, on: bool);
        #[qinvokable]
        fn refresh_leagues(self: &Backend);
        #[qinvokable]
        fn hide_overlay(self: Pin<&mut Backend>);
        #[qinvokable]
        fn toggle_game(self: &Backend);
        /// Search again with the spec as edited in the overlay.
        #[qinvokable]
        fn search(self: Pin<&mut Backend>);
        /// The overlay's edits to its spec, each applied at once (`overlay::edit`). A filter is
        /// its row `index`, a bound "min" or "max".
        #[qinvokable]
        fn toggle_filter(self: Pin<&mut Backend>, index: i32);
        #[qinvokable]
        fn set_bound(self: Pin<&mut Backend>, index: i32, bound: &QString, value: f64);
        #[qinvokable]
        fn clear_bound(self: Pin<&mut Backend>, index: i32, bound: &QString);
        #[qinvokable]
        fn toggle_base(self: Pin<&mut Backend>);
        #[qinvokable]
        fn toggle_widened(self: Pin<&mut Backend>);
        /// How far Widen spreads at the stat tolerance `tolerance`, for Settings → Trade.
        #[qinvokable]
        fn widened_tolerance(self: &Backend, tolerance: i32) -> i32;
        #[qinvokable]
        fn step_corrupted_search(self: Pin<&mut Backend>);
        /// A rarity by its name ("non-unique").
        #[qinvokable]
        fn choose_rarity(self: Pin<&mut Backend>, rarity: &QString);
        #[qinvokable]
        fn toggle_sellers(self: Pin<&mut Backend>);
        /// The listing in row `row` was clicked: its item opens in the pane, or closes there.
        #[qinvokable]
        fn click_listing(self: Pin<&mut Backend>, row: i32);
        /// Hide or Esc in the item pane: it closes.
        #[qinvokable]
        fn close_listing(self: Pin<&mut Backend>);
        /// Where the overlay starts on the monitor with a pane `pane` pixels wide open on its
        /// right (`placement`).
        #[qinvokable]
        fn with_pane_left_edge(self: &Backend, x: i32, width: i32, pane: i32, screen: &QSizeF) -> i32;
        #[qinvokable]
        fn check_text(self: &Backend, text: &QString) -> QString;
        #[qinvokable]
        fn mark_map_mod(self: &Backend, mod_template: &QString, level: &QString);
        /// Build the stash search excluding `deadly` (a JSON list of templates) for game
        /// `game` (its index in `Game::ALL`); it arrives through `stash_search_ready`.
        #[qinvokable]
        fn copy_stash_search(self: &Backend, game: i32, deadly: &QString);
        /// A window reached a point a measuring run waits for: "shown", "result", "hidden",
        /// "settings" or "manual".
        #[qinvokable]
        fn measure_mark(self: &Backend, mark: &QString);

        #[qinvokable]
        fn open_settings_window(self: Pin<&mut Backend>);
        #[qinvokable]
        fn save_overlay(self: &Backend);
        #[qinvokable]
        fn place_overlay(self: Pin<&mut Backend>, corner: &QPointF, width: i32, screen: &QSizeF);
        #[qinvokable]
        fn overlay_corner(self: &Backend, side: i32, margin_side: i32, margin_top: i32, width: i32, screen: &QSizeF) -> QPointF;
        #[qinvokable]
        fn overlay_height_limit(self: &Backend, top: i32, screen: &QSizeF) -> i32;
        #[qinvokable]
        fn dragged_width(self: &Backend, x: f64, width: f64, dx: f64, screen: &QSizeF, content_width: i32) -> i32;
        #[qinvokable]
        fn dragged_height(self: &Backend, y: f64, height: f64, dy: f64, screen: &QSizeF) -> i32;
        #[qinvokable]
        fn check_updates(self: &Backend);
        #[qinvokable]
        fn install_update(self: &Backend);
        #[qinvokable]
        fn restart_app(self: &Backend);
        #[qinvokable]
        fn relaunch(self: &Backend) -> QString;

        #[qsignal]
        fn open_settings(self: Pin<&mut Backend>);
        #[qsignal]
        fn open_about(self: Pin<&mut Backend>);
        #[qsignal]
        fn open_manual(self: Pin<&mut Backend>);
        #[qsignal]
        fn open_currency(self: Pin<&mut Backend>);
        /// Open a link in the default browser (hotkey actions; QML calls Qt.openUrlExternally).
        #[qsignal]
        fn open_url(self: Pin<&mut Backend>, url: QString);
        /// The stash search `copy_stash_search` asked for, as JSON (`text`, `notice`, `warn`).
        #[qsignal]
        fn stash_search_ready(self: Pin<&mut Backend>, search: QString);
    }

    impl cxx_qt::Threading for Backend {}
    impl cxx_qt::Initialize for Backend {}
}

use crate::config::{Config, Game};
use crate::edited_spec::{Bound, EditedSpec};
use crate::list_model::qml_row;
use crate::overlay_view::OverlayView;
use crate::platform::{Desktop, Platform};
use crate::theme::{self, Theme};
use crate::trade::RaritySearch;
use crate::{Event, config, overlay, placement, rt, send_event};
use cxx_qt::Threading;
use cxx_qt_lib::{QPointF, QSizeF, QString};
use std::pin::Pin;
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
pub struct BackendRust {
    overlay_visible: bool,
    copying: bool,
    overlay_state: QString,
    rate_wait: i32,
    rate_warning: QString,
    title: QString,
    message: QString,
    check: i32,
    spec: QString,
    edited: bool,
    ninja: QString,
    ninja_detail: QString,
    /// Bulk exchange offers as JSON (`exchange::Exchange`), or empty.
    exchange: QString,
    /// Map check view as JSON (`mapcheck::MapView`), or empty.
    map_info: QString,
    /// -1 from the start (`initialize`): no listing is open until one is clicked.
    open_listing: i32,
    item_pane: QString,
    overlay_max_height: i32,
    snapshot_dir: QString,
    demo_text: QString,
    measuring: bool,
    trade_url: QString,
    /// What to list the item at (`suggest::Suggestion::text`), or empty before the listings.
    suggestion: QString,
    info_url: QString,
    info_label: QString,
    game_label: QString,
    /// How the app works with this desktop, as JSON (`platform::DesktopInfo`).
    desktop_info: QString,
    /// Why the last shortcut change didn't apply (e.g. the key is taken), or empty.
    shortcut_error: QString,
    /// The last recorded key combination, checked for conflicts (JSON `platform::ShortcutCheck`).
    shortcut_check: QString,
    leagues: QString,
    overlay_screen: QString,
    side: i32,
    overlay_width: i32,
    margin_top: i32,
    margin_side: i32,
    pinned: bool,
    version: QString,
    update_version: QString,
    update_url: QString,
    update_notes: QString,
    update_mode: QString,
    update_status: QString,
    update_busy: bool,
    update_ready: bool,
    last_checked: QString,
    theme_looks: QString,
    breeze_style: bool,
    text_scale: f64,
}

type UiFn = Box<dyn FnOnce(Pin<&mut qobject::Backend>) + Send>;
static UI: OnceLock<Mutex<cxx_qt::CxxQtThread<qobject::Backend>>> = OnceLock::new();

/// Run `f` on the Qt thread with the Backend object.
pub fn ui(f: impl FnOnce(Pin<&mut qobject::Backend>) + Send + 'static) {
    if let Some(t) = UI.get() {
        let f: UiFn = Box::new(f);
        let _ = t.lock().unwrap().queue(f);
    }
}

/// Looting Glass's User-Agent for what QML loads from the network (cpp/main.cpp), as
/// NUL-terminated UTF-8 in `buf`. Returns the size it needs with the NUL: when that's more than
/// `len`, nothing is written and the caller asks again with a bigger buffer.
#[unsafe(no_mangle)]
extern "C" fn lootingglass_user_agent(buf: *mut u8, len: usize) -> usize {
    let agent = Config::current().user_agent();
    let needed = agent.len() + 1;
    if !buf.is_null() && needed <= len {
        // SAFETY: the caller passes a writable buffer of `len` bytes, and `needed <= len`.
        unsafe {
            std::ptr::copy_nonoverlapping(agent.as_ptr(), buf, agent.len());
            *buf.add(agent.len()) = 0;
        }
    }
    needed
}

pub fn q(s: impl AsRef<str>) -> QString {
    QString::from(s.as_ref())
}

/// A single value as JSON text for QML. Our values serialize without fail (plain structs, string
/// keys), so an empty string would only ever stand in for a bug.
pub fn json(value: &impl serde::Serialize) -> QString {
    q(serde_json::to_string(value).unwrap_or_default())
}

fn to_screen(size: &QSizeF) -> placement::ScreenSize {
    placement::ScreenSize { width: size.width().round() as i32, height: size.height().round() as i32 }
}

/// Push config-derived values (game label, overlay geometry, colours, text size) to QML.
pub fn apply_config(cfg: &Config) {
    ui(config_values(cfg));
}

fn config_values(cfg: &Config) -> impl FnOnce(Pin<&mut qobject::Backend>) + Send + 'static {
    let label = q(format!("{} · {}", cfg.game.short(), cfg.league()));
    let o = cfg.overlay.clone();
    let info_label = q(cfg.links.site.label());
    let looks = Theme::from_config(&cfg.appearance).looks(cfg.appearance.mode);
    let looks = q(serde_json::to_string(&looks).unwrap_or_default());
    let text_scale = cfg.appearance.text_size.scale();
    move |mut b| {
        b.as_mut().set_game_label(label);
        b.as_mut().set_info_label(info_label);
        b.as_mut().set_overlay_screen(q(&o.screen));
        b.as_mut().set_side(o.side as i32);
        b.as_mut().set_overlay_width(o.width);
        b.as_mut().set_overlay_max_height(o.max_height);
        b.as_mut().set_margin_top(o.margin_top);
        b.as_mut().set_margin_side(o.margin_side);
        b.as_mut().set_pinned(o.pinned);
        b.as_mut().set_theme_looks(looks);
        b.as_mut().set_text_scale(text_scale);
    }
}

impl cxx_qt::Initialize for qobject::Backend {
    fn initialize(mut self: Pin<&mut Self>) {
        // Dev aid: LOOTINGGLASS_SNAPSHOT=<dir> makes QML save overlay/settings screenshots there.
        if let Ok(dir) = std::env::var(crate::dev::SNAPSHOT) {
            self.as_mut().set_snapshot_dir(q(dir));
            // Sample text for the manual check window screenshot.
            if let Some(t) = crate::dev::item_text(crate::dev::DEMO) {
                self.as_mut().set_demo_text(q(t));
            }
        }
        self.as_mut().set_measuring(crate::dev::is_set(crate::dev::MEASURE));
        self.as_mut().set_open_listing(-1);
        self.as_mut().set_version(q(env!("CARGO_PKG_VERSION")));
        self.as_mut().set_breeze_style(crate::STYLE.get() == Some(&theme::Style::Breeze));
        let _ = UI.set(Mutex::new(self.qt_thread()));
        // Set right away rather than queued, so the windows open in their colours.
        config_values(&Config::current())(self.as_mut());
        crate::start_background();
    }
}

impl qobject::Backend {
    fn config_json(&self) -> QString {
        q(serde_json::to_string(&*Config::current()).unwrap_or_default())
    }

    fn config_path(&self) -> QString {
        q(Config::dir().join("config.toml").display().to_string())
    }

    fn log_folder_url(&self) -> QString {
        q(crate::log_file::folder_url(&Config::dir()))
    }

    /// Returns an empty string on success, otherwise an error message.
    fn save_config(self: Pin<&mut Self>, json: &QString) -> QString {
        let res = serde_json::from_str::<Config>(&json.to_string()).map_err(anyhow::Error::from).and_then(Config::save_edited);
        match res {
            Ok(c) => {
                let game = c.game;
                send_event(Event::SetGame(game));
                // Listed again once they're registered, so a changed chat command shows its keys.
                rt().spawn(async {
                    Desktop::reload_shortcuts().await;
                    refresh_shortcuts().await;
                });
                QString::default()
            }
            Err(e) => q(e.to_string()),
        }
    }

    fn tray_clicks(&self) -> QString {
        json(&crate::tray_click::choices())
    }

    /// Appearance settings not saved yet (JSON `config::AppearanceConfig`), as `theme::Preview`.
    fn theme_preview(&self, appearance_json: &QString) -> QString {
        let appearance = serde_json::from_str(&appearance_json.to_string()).unwrap_or_default();
        let preview = theme::preview(&appearance, crate::DESKTOP_COLORS.get().copied().unwrap_or(true));
        q(serde_json::to_string(&preview).unwrap_or_default())
    }

    /// The theme code for three colour fields, or an empty string while one isn't a colour.
    fn theme_code(&self, background: &QString, accent: &QString, selection_bar: &QString) -> QString {
        let code = theme::code(&background.to_string(), &accent.to_string(), &selection_bar.to_string());
        q(code.unwrap_or_default())
    }

    fn configure_shortcuts(&self) {
        rt().spawn(Desktop::configure_shortcuts());
    }

    fn refresh_shortcuts(&self) {
        rt().spawn(refresh_shortcuts());
    }

    /// Bind shortcuts to Qt key combinations (0 = none), then show the updated list.
    fn bind_shortcuts(&self, keys: &QString) {
        let keys: Vec<(String, i32)> = match serde_json::from_str::<std::collections::BTreeMap<String, i32>>(&keys.to_string()) {
            Ok(keys) => keys.into_iter().collect(),
            Err(e) => {
                log::error!("bind_shortcuts: {e}");
                return;
            }
        };
        shortcut_task(async move { Desktop::set_shortcuts(&keys).await });
    }

    fn use_shortcut_file(&self, path: &QString) {
        let path = path.to_string();
        shortcut_task(async move { Desktop::use_shortcut_file(&path).await });
    }

    /// Text and conflicts for a recorded key combination; the answer arrives as `shortcut_check`.
    fn check_shortcut(&self, id: &QString, key: i32) {
        let id = id.to_string();
        rt().spawn(async move {
            let c = Desktop::check_shortcut(&id, key).await;
            let json = q(serde_json::to_string(&c).unwrap_or_default());
            ui(move |b| b.set_shortcut_check(json));
        });
    }

    fn block_shortcuts(&self, on: bool) {
        crate::shortcut_pause::set(on);
    }

    fn refresh_leagues(&self) {
        let ua = Config::current().user_agent();
        rt().spawn(async move {
            let mut map = serde_json::Map::new();
            for g in Game::ALL {
                let key = g.name().to_string();
                match crate::trade::leagues(g, &ua).await {
                    Ok(l) => {
                        map.insert(key, l.into());
                    }
                    Err(e) => log::warn!("leagues for {}: {e}", g.short()),
                }
            }
            let s = q(serde_json::Value::Object(map).to_string());
            ui(move |b| b.set_leagues(s));
        });
    }

    /// Close the overlay and give the game back the keyboard.
    pub fn hide_overlay(self: Pin<&mut Self>) {
        if *self.overlay_visible() {
            log::info!("overlay closed");
        }
        self.set_overlay_visible(false);
        rt().spawn(Desktop::focus_game());
    }

    fn toggle_game(&self) {
        send_event(Event::ToggleGame);
    }

    /// Persist the monitor, size and position chosen by moving and resizing the overlay.
    fn save_overlay(&self) {
        let (screen, width, max_height) = (self.overlay_screen().to_string(), *self.overlay_width(), *self.overlay_max_height());
        let (margin_top, margin_side, pinned) = (*self.margin_top(), *self.margin_side(), *self.pinned());
        rt().spawn(async move {
            let saved = Config::update(|c| {
                let o = &mut c.overlay;
                (o.screen, o.width, o.max_height, o.margin_top, o.margin_side, o.pinned) =
                    (screen, width, max_height, margin_top, margin_side, pinned);
            });
            if let Err(e) = saved.await {
                log::error!("saving the overlay's place: {e:#}");
            }
        });
    }

    /// Move the top-left corner of the overlay, shown `width` pixels wide, to `corner` on a
    /// monitor of the given size, kept on it. Saving is left to the caller.
    fn place_overlay(mut self: Pin<&mut Self>, corner: &QPointF, width: i32, screen: &QSizeF) {
        let side = config::Side::from_index(*self.side());
        let margins = placement::margins_at(corner.x(), corner.y(), side, to_screen(screen), width);
        self.as_mut().set_margin_top(margins.top);
        self.as_mut().set_margin_side(margins.side);
    }

    // The next two take everything they depend on as arguments, so QML bindings on them follow
    // changes to any of it.

    /// Where the overlay's top-left corner is on a monitor of the given size.
    fn overlay_corner(&self, side: i32, margin_side: i32, margin_top: i32, width: i32, screen: &QSizeF) -> QPointF {
        let margins = placement::Margins { top: margin_top, side: margin_side };
        let (x, y) = placement::corner(margins, config::Side::from_index(side), to_screen(screen), width);
        QPointF::new(x.into(), y.into())
    }

    /// The tallest the overlay may be with its top `top` pixels down the monitor.
    fn overlay_height_limit(&self, top: i32, screen: &QSizeF) -> i32 {
        placement::height_limit(top, to_screen(screen))
    }

    /// The overlay's width for its free side edge dragged `dx` pixels, from `width` at `x`,
    /// at least the `content_width` its contents need.
    fn dragged_width(&self, x: f64, width: f64, dx: f64, screen: &QSizeF, content_width: i32) -> i32 {
        placement::dragged_width(x, width, dx, config::Side::from_index(*self.side()), to_screen(screen), content_width)
    }

    /// The overlay's height for its bottom edge dragged `dy` pixels, from `height` at `y`.
    fn dragged_height(&self, y: f64, height: f64, dy: f64, screen: &QSizeF) -> i32 {
        placement::dragged_height(y, height, dy, to_screen(screen))
    }

    /// Manual check: validate pasted text, then price check it like a hotkey copy.
    /// Returns an error message, or "" when the check was started.
    fn check_text(&self, text: &QString) -> QString {
        let text = text.to_string();
        if crate::item::parse(&text).is_none() {
            return q("That doesn't look like Path of Exile item text. Copy an item in game with Ctrl+C and paste it here.");
        }
        send_event(Event::CheckText(text));
        QString::default()
    }

    fn mark_map_mod(&self, mod_template: &QString, level: &QString) {
        // From QML: a panic in an invokable would take the whole app down.
        match level.to_string().parse() {
            Ok(level) => send_event(Event::MarkMapMod(mod_template.to_string(), level)),
            Err(e) => log::error!("map mark from the overlay: {e}"),
        }
    }

    fn copy_stash_search(&self, game: i32, deadly: &QString) {
        let Some(&game) = usize::try_from(game).ok().and_then(|i| Game::ALL.get(i)) else {
            return log::error!("no game {game}");
        };
        match serde_json::from_str::<Vec<String>>(&deadly.to_string()) {
            Ok(deadly) => send_event(Event::StashSearch(game, deadly)),
            Err(e) => log::error!("bad deadly mods from Settings: {e}"),
        }
    }

    fn open_settings_window(self: Pin<&mut Self>) {
        self.open_settings();
    }

    fn check_updates(&self) {
        // The About page shows the result itself.
        rt().spawn(async {
            crate::update::check().await;
        });
    }

    fn install_update(&self) {
        rt().spawn(crate::update::install());
    }

    fn restart_app(&self) {
        crate::update::restart();
    }

    /// Starts this copy again (for a theme that changes the style), or says why it couldn't.
    fn relaunch(&self) -> QString {
        let e = match std::env::current_exe() {
            Ok(exe) => crate::update::relaunch(&exe),
            Err(e) => e,
        };
        q(format!("Couldn't restart Looting Glass: {e}. Start it again yourself."))
    }

    fn search(self: Pin<&mut Self>) {
        overlay::search(self);
    }

    fn toggle_filter(self: Pin<&mut Self>, index: i32) {
        if let Some(row) = qml_row(index, "the overlay's filters") {
            overlay::edit(self, move |spec| spec.toggle_filter(row));
        }
    }

    fn set_bound(self: Pin<&mut Self>, index: i32, bound: &QString, value: f64) {
        self.edit_bound(index, bound, move |spec, index, bound| spec.set_bound(index, bound, value));
    }

    fn clear_bound(self: Pin<&mut Self>, index: i32, bound: &QString) {
        self.edit_bound(index, bound, EditedSpec::clear_bound);
    }

    /// Edit the bound QML names, `bound` ("min" or "max") of the filter in row `index`.
    fn edit_bound(self: Pin<&mut Self>, index: i32, bound: &QString, edit: impl FnOnce(&mut EditedSpec, usize, Bound) + Send + 'static) {
        let Some(row) = qml_row(index, "the overlay's filters") else { return };
        // From QML: a panic in an invokable would take the whole app down.
        match bound.to_string().parse::<Bound>() {
            Ok(bound) => overlay::edit(self, move |spec| edit(spec, row, bound)),
            Err(e) => log::error!("filter bound from the overlay: {e}"),
        }
    }

    fn toggle_base(self: Pin<&mut Self>) {
        overlay::edit(self, EditedSpec::toggle_base);
    }

    fn toggle_widened(self: Pin<&mut Self>) {
        overlay::edit(self, EditedSpec::toggle_widened);
    }

    fn widened_tolerance(&self, tolerance: i32) -> i32 {
        // The Settings box stays within 0–50, so neither conversion loses anything.
        let widened = crate::trade::widened_tolerance(u32::try_from(tolerance).unwrap_or(0));
        i32::try_from(widened).unwrap_or(i32::MAX)
    }

    fn step_corrupted_search(self: Pin<&mut Self>) {
        overlay::edit(self, EditedSpec::step_corrupted_search);
    }

    fn choose_rarity(self: Pin<&mut Self>, rarity: &QString) {
        match rarity.to_string().parse::<RaritySearch>() {
            Ok(rarity) => overlay::edit(self, move |spec| spec.choose_rarity(rarity)),
            Err(e) => log::error!("rarity from the overlay: {e}"),
        }
    }

    fn toggle_sellers(self: Pin<&mut Self>) {
        overlay::edit(self, EditedSpec::toggle_sellers);
    }

    fn click_listing(self: Pin<&mut Self>, row: i32) {
        if let Some(row) = qml_row(row, "the overlay's listings") {
            overlay::change(self, move |view| view.click_listing(row));
        }
    }

    fn close_listing(self: Pin<&mut Self>) {
        overlay::change(self, OverlayView::close_listing);
    }

    fn with_pane_left_edge(&self, x: i32, width: i32, pane: i32, screen: &QSizeF) -> i32 {
        placement::with_pane_left_edge(x, width, pane, to_screen(screen))
    }

    fn measure_mark(&self, mark: &QString) {
        match crate::measure::Mark::from_name(&mark.to_string()) {
            Some(mark) => crate::measure::mark(mark),
            None => log::error!("measure: unknown mark {mark}"),
        }
    }
}

/// Run a change to the shortcuts, then show its error, if any, and the updated list.
fn shortcut_task(change: impl std::future::Future<Output = anyhow::Result<()>> + Send + 'static) {
    rt().spawn(async move {
        let err = match change.await {
            Ok(()) => String::new(),
            Err(e) => format!("{e:#}"),
        };
        ui(move |b| b.set_shortcut_error(q(err)));
        refresh_shortcuts().await;
    });
}

/// List the shortcuts anew, for Settings.
async fn refresh_shortcuts() {
    let list = Desktop::shortcut_list().await;
    crate::chat_commands_model::show_keys(list.rows.clone());
    crate::shortcut_rows_model::replace(list);
}

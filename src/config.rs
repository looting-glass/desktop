use crate::named_enum::named_enum;
use crate::shared::Shared;
use crate::text_size::TextSize;
use crate::tray_click::TrayClick;
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

/// The config in use. Only `Config::update` and `Config::save_edited` change it.
static LIVE: LazyLock<Shared<Config>> = LazyLock::new(|| {
    let mut c = Config::load();
    // Dev aid: LOOTINGGLASS_GAME=poe1|poe2 overrides the game for this run (e.g. for screenshots).
    match std::env::var("LOOTINGGLASS_GAME").as_deref() {
        Ok("poe1") => c.game = Game::Poe1,
        Ok("poe2") => c.game = Game::Poe2,
        _ => {}
    }
    Shared::new(c)
});

/// Set by `Config::load` when the file couldn't be used (`take_load_problem`).
static LOAD_PROBLEM: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Named "poe1" and "poe2" in the config, QML and the leagues list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(into = "&'static str", try_from = "String")]
pub enum Game {
    #[default]
    Poe1,
    Poe2,
}

named_enum!(Game, "game", { Poe1 => "poe1", Poe2 => "poe2" });

impl Game {
    /// The game's name, which is also its window's title (`detect` tells the games apart by it).
    pub fn label(self) -> &'static str {
        match self {
            Game::Poe1 => "Path of Exile",
            Game::Poe2 => "Path of Exile 2",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Game::Poe1 => "PoE 1",
            Game::Poe2 => "PoE 2",
        }
    }
    pub fn other(self) -> Game {
        match self {
            Game::Poe1 => Game::Poe2,
            Game::Poe2 => Game::Poe1,
        }
    }
    /// Base URL of the trade API, e.g. `https://www.pathofexile.com/api/trade2`.
    pub fn api(self) -> &'static str {
        match self {
            Game::Poe1 => "https://www.pathofexile.com/api/trade",
            Game::Poe2 => "https://www.pathofexile.com/api/trade2",
        }
    }
    /// Path segment between the endpoint and the league (`poe2/` realm for PoE 2).
    pub fn realm_path(self) -> &'static str {
        match self {
            Game::Poe1 => "",
            Game::Poe2 => "poe2/",
        }
    }
    pub fn realm(self) -> &'static str {
        match self {
            Game::Poe1 => "pc",
            Game::Poe2 => "poe2",
        }
    }
    /// The trade site's page for a search the API ran, so the player can see it in full.
    pub fn web_search(self, league: &str, id: &str) -> String {
        self.trade_site_page("search", league, id)
    }
    /// The trade site's page for a bulk exchange search the API ran.
    pub fn web_exchange(self, league: &str, id: &str) -> String {
        self.trade_site_page("exchange", league, id)
    }
    fn trade_site_page(self, page: &str, league: &str, id: &str) -> String {
        // PoE 2's trade site moved to its own domain; its API stays at `api()`.
        let site = match self {
            Game::Poe1 => "https://www.pathofexile.com/trade",
            Game::Poe2 => "https://pathofexile2.com/trade",
        };
        format!("{site}/{page}/{}{}/{id}", self.realm_path(), urlencode(league))
    }
}

pub fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameConfig {
    pub league: String,
    /// Trades pinned in the currency window, in the order pinned.
    pub currency_pins: Vec<CurrencyPin>,
    /// The map check's marked map (PoE 1) or waystone (PoE 2) mods.
    pub map_check: MapMarks,
    /// 0.8.0's name for `map_check` (`[poe1.map_mods]`); read once and moved on load, never
    /// written back.
    #[serde(default, skip_serializing)]
    pub map_mods: Option<MapMarks>,
}

/// A trade pinned in the currency window: what you have and what you want, as Currency
/// Exchange ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencyPin {
    pub have: String,
    pub want: String,
}

impl GameConfig {
    /// Pin `pin` at the end of the pins, or unpin it. Pinning twice keeps one pin.
    pub fn pin_currency(&mut self, pin: CurrencyPin, on: bool) {
        self.currency_pins.retain(|p| *p != pin);
        if on {
            self.currency_pins.push(pin);
        }
    }
}

impl Default for GameConfig {
    fn default() -> Self {
        Self { league: "Standard".into(), currency_pins: Vec::new(), map_check: MapMarks::default(), map_mods: None }
    }
}

/// The map check: a price check on a PoE 1 map or PoE 2 waystone also lists its mods, coloured
/// by the player's marks (`GameConfig::map_check`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MapCheckConfig {
    pub enabled: bool,
    /// 0.9 to 0.11 kept PoE 1's marks here; read once and moved to `[poe1.map_check]` on load,
    /// never written back.
    #[serde(flatten, skip_serializing)]
    pub old_marks: MapMarks,
}

impl Default for MapCheckConfig {
    fn default() -> Self {
        Self { enabled: true, old_marks: MapMarks::default() }
    }
}

/// One game's map mods marked as unrunnable ("deadly") or best avoided ("annoying"), as templates
/// with numbers replaced by `#` ("Monsters reflect #% of Elemental Damage"), so a mark covers
/// every roll of the mod.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MapMarks {
    pub deadly: Vec<String>,
    pub annoying: Vec<String>,
}

impl MapMarks {
    pub fn is_empty(&self) -> bool {
        self.deadly.is_empty() && self.annoying.is_empty()
    }
}

/// The player's own chat commands (`chat.rs` has the built-in ones).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ChatConfig {
    pub commands: Vec<OwnCommand>,
    /// The number in the last id handed out, so a deleted command's id is never reused: a key
    /// still bound to it in a window manager's config must not send another command.
    pub last_id: u32,
}

impl ChatConfig {
    /// Give the commands added in Settings or by hand (without an id yet) their ids, and drop the
    /// ones left empty. Returns whether anything changed, which then needs saving.
    pub fn assign_ids(&mut self) -> bool {
        let before = self.commands.len();
        self.commands.retain(|c| !c.line.trim().is_empty());
        let mut changed = self.commands.len() != before;
        for command in self.commands.iter_mut().filter(|c| c.id.is_empty()) {
            self.last_id += 1;
            command.id = format!("chat-{}", self.last_id);
            changed = true;
        }
        changed
    }
}

/// A chat line the player made a shortcut for, such as `/afk back in 5`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct OwnCommand {
    /// "chat-1": the name the desktop and `lootingglass trigger` know its shortcut by.
    #[serde(default)]
    pub id: String,
    pub line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    #[default]
    Right,
}

impl Side {
    /// The side from its number in QML (`Side as i32`).
    pub fn from_index(index: i32) -> Self {
        if index == Side::Left as i32 { Side::Left } else { Side::Right }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Which game price checks are made against.
    pub game: Game,
    pub poe1: GameConfig,
    pub poe2: GameConfig,
    pub trade: TradeConfig,
    pub overlay: OverlayConfig,
    pub appearance: AppearanceConfig,
    pub updates: UpdatesConfig,
    pub links: LinksConfig,
    pub map_check: MapCheckConfig,
    pub chat: ChatConfig,
    pub tray: TrayConfig,
    /// Optional contact info appended to the User-Agent (GGG asks API clients to identify themselves).
    pub contact: String,
    /// Global hotkeys, on platforms where Looting Glass registers them itself (Windows). On Linux
    /// they are bound in the desktop's shortcut settings through the GlobalShortcuts portal.
    #[cfg(windows)]
    pub shortcuts: ShortcutsConfig,
    /// Hyprland: the file Looting Glass writes its shortcuts' binds to, and their keys. Left out
    /// of the file until it's set up in *Settings → Shortcuts*.
    #[cfg(target_os = "linux")]
    #[serde(skip_serializing_if = "HyprlandConfig::is_unset")]
    pub hyprland: HyprlandConfig,
}

/// Hyprland's shortcuts, which Looting Glass binds in a file the user's config sources.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HyprlandConfig {
    /// Where the binds go, chosen when it's set up, such as `~/.config/hypr/lootingglass.lua`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<PathBuf>,
    pub keys: ShortcutsConfig,
}

#[cfg(target_os = "linux")]
impl HyprlandConfig {
    fn is_unset(&self) -> bool {
        *self == HyprlandConfig::default()
    }
}

/// Keys Looting Glass binds itself (Windows hotkeys, and Hyprland's in a file of its own), as
/// "Ctrl+Shift+D"-style strings by shortcut id (`shortcut_list`); empty is unassigned, and a
/// shortcut not listed has its default keys.
/// Before chat commands these were fields named like the ids with `_` (`price_check`), which
/// still read.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(from = "std::collections::BTreeMap<String, String>")]
pub struct ShortcutsConfig(std::collections::BTreeMap<String, String>);

impl From<std::collections::BTreeMap<String, String>> for ShortcutsConfig {
    fn from(keys: std::collections::BTreeMap<String, String>) -> Self {
        ShortcutsConfig(keys.into_iter().map(|(id, keys)| (id.replace('_', "-"), keys)).collect())
    }
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect()).unwrap_or_default()
}

impl ShortcutsConfig {
    /// The keys of shortcut `id`, given its default in the portal's notation ("CTRL+D").
    pub fn keys(&self, id: &str, default: Option<&str>) -> String {
        match self.0.get(id) {
            Some(keys) => keys.clone(),
            // "CTRL+SHIFT+D" as the settings field spells it: "Ctrl+Shift+D".
            None => default.map(|keys| keys.split('+').map(title_case).collect::<Vec<_>>().join("+")).unwrap_or_default(),
        }
    }

    /// Give shortcut `id` these keys, or none with an empty string.
    pub fn set(&mut self, id: &str, keys: String) {
        self.0.insert(id.into(), keys);
    }
}

/// Which sellers' listings a search asks for, by the trade site's own ids (the same in both games).
/// Written by name, and read leniently in the config (`read`), as `TradeConfig` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(into = "&'static str")]
pub enum ListingStatus {
    /// Instant buyout from the seller's shop, whether they're there or not: how nearly everyone
    /// trades now.
    #[default]
    Securable,
    /// Instant buyout, and sellers online to trade in person (the legacy way).
    Available,
    Any,
}

named_enum!(ListingStatus, "listing status", { Securable => "securable", Available => "available", Any => "any" });

impl ListingStatus {
    /// A status in the config. `online` (in person, online) was the default before instant buyout
    /// was, so it's in nearly every config without having been chosen: it reads as the new
    /// default. So does a status this version doesn't know, since a typo shouldn't cost the
    /// player the rest of their settings.
    fn read<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(match name.as_str() {
            "online" => Self::default(),
            _ => name.parse().unwrap_or_else(|e| {
                log::warn!("{e}, so instant buyout");
                Self::default()
            }),
        })
    }

    /// Whether a search for this status finds sellers who trade in person, whose old listings
    /// may be an AFK seller's (`suggest::is_stale`).
    pub fn takes_in_person(self) -> bool {
        match self {
            Self::Securable => false,
            Self::Available | Self::Any => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TradeConfig {
    #[serde(deserialize_with = "ListingStatus::read")]
    pub status: ListingStatus,
    /// Stat filters search the rolled value give or take this percentage.
    pub stat_tolerance: u32,
    /// With advanced item text (Ctrl+Alt+C), set a stat's minimum to the bottom of its tier's
    /// roll range instead of applying `stat_tolerance`.
    pub min_from_tier: bool,
    /// Leave stat filters' maximum empty, so they search at least the minimum. Off by default:
    /// without a max, listings can roll far from the item checked (better, or for a minus roll
    /// nearer zero), and their prices say little about what it's worth.
    pub min_only: bool,
    /// Search as soon as a price check has made the filters. Off, the overlay shows them and the
    /// first search waits for Search, so the filters can be picked before it spends a request.
    pub auto_search: bool,
    /// Number of listings to fetch and show.
    pub max_results: u32,
}

impl Default for TradeConfig {
    fn default() -> Self {
        Self {
            status: ListingStatus::default(),
            stat_tolerance: 20,
            min_from_tier: false,
            min_only: false,
            auto_search: true,
            max_results: 20,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LinksConfig {
    /// Where "open item info" (hotkey and overlay button) goes: "poedb" (default) or "wiki".
    pub site: crate::links::InfoSite,
}

/// The tray icon (Settings → Shortcuts).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TrayConfig {
    /// The window a left click on the icon opens.
    #[serde(deserialize_with = "known_or_default")]
    pub click: TrayClick,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatesConfig {
    /// Look for a newer release on GitHub at start-up and once a day.
    pub check: bool,
}

impl Default for UpdatesConfig {
    fn default() -> Self {
        Self { check: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlayConfig {
    /// The monitor it was moved to (its name, like "DP-1"); empty = the game's.
    pub screen: String,
    pub side: Side,
    pub margin_top: i32,
    pub margin_side: i32,
    pub width: i32,
    /// Height cap in pixels; 0 = fit content up to the screen height.
    pub max_height: i32,
    /// Keep the overlay open when the game is clicked (close with ✕ or Esc only).
    pub pinned: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self { screen: String::new(), side: Side::Right, margin_top: 80, margin_side: 24, width: 380, max_height: 0, pinned: false }
    }
}

/// Colours (Settings → Appearance); `theme::Theme` reads them.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    /// "system" (the desktop's colours), a preset id like "looting-glass", or "custom".
    pub theme: String,
    /// Which variant of a preset: light, dark, or the one matching the system's mode.
    #[serde(deserialize_with = "known_or_default")]
    pub mode: ColorMode,
    /// The Custom theme's colours as a theme code (`lg1:1a1a24,8859a4,8859a4`).
    pub colors: String,
    /// How large the text is in every window, a step from the desktop's font.
    #[serde(deserialize_with = "known_or_default")]
    pub text_size: TextSize,
}

/// Each platform keeps the look it had before themes: KDE follows its colour scheme; Windows
/// shows the dark Looting Glass palette of the README screenshots, whatever the system mode.
impl Default for AppearanceConfig {
    fn default() -> Self {
        let (theme, mode) = if cfg!(windows) { ("looting-glass", ColorMode::Dark) } else { ("system", ColorMode::System) };
        Self { theme: theme.into(), mode, colors: String::new(), text_size: TextSize::default() }
    }
}

/// Reads a setting written as a word, or keeps its default when the word isn't one it knows, so a
/// typo in one key (`mode = "auto"`, after the page's *Auto*) doesn't throw away the whole file.
fn known_or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    use serde::de::IntoDeserializer;
    let word = String::deserialize(d)?;
    T::deserialize(word.as_str().into_deserializer()).or_else(|e: serde::de::value::Error| {
        log::warn!("config: {e}; using the default");
        Ok(T::default())
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    #[default]
    System,
    Light,
    Dark,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game: Game::Poe1,
            poe1: GameConfig::default(),
            poe2: GameConfig::default(),
            trade: TradeConfig::default(),
            overlay: OverlayConfig::default(),
            appearance: AppearanceConfig::default(),
            updates: UpdatesConfig::default(),
            links: LinksConfig::default(),
            map_check: MapCheckConfig::default(),
            chat: ChatConfig::default(),
            tray: TrayConfig::default(),
            contact: String::new(),
            #[cfg(windows)]
            shortcuts: ShortcutsConfig::default(),
            #[cfg(target_os = "linux")]
            hyprland: HyprlandConfig::default(),
        }
    }
}

impl Config {
    pub fn dir() -> PathBuf {
        dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("lootingglass")
    }
    /// What was wrong with the config file at start, once, for the app to tell the player when
    /// it can show a notification.
    pub fn take_load_problem() -> Option<String> {
        LOAD_PROBLEM.lock().unwrap().take()
    }

    fn path() -> PathBuf {
        Self::dir().join("config.toml")
    }

    pub fn load() -> Self {
        Self::migrate_from_old_names();
        let path = Self::path();
        let first_start = !path.exists();
        let (mut c, problem) = Self::load_from(&path);
        if let Some(problem) = problem {
            log::error!("{problem}");
            *LOAD_PROBLEM.lock().unwrap() = Some(problem);
        }
        // A first start writes the defaults; chat commands added by hand get their ids before
        // anything binds them.
        if (c.chat.assign_ids() || first_start)
            && let Err(e) = c.save()
        {
            log::error!("saving config: {e}");
        }
        c
    }

    /// The config in the file at `path`, and what to tell the player if it couldn't be used. A
    /// file that can't be read is kept beside it (`config.toml.broken`) rather than overwritten
    /// with the defaults by the next save, so the player's settings aren't lost.
    fn load_from(path: &Path) -> (Self, Option<String>) {
        let error = match std::fs::read_to_string(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), None),
            // Not UTF-8, not readable: kept aside too, or the next save would replace it.
            Err(e) => e.to_string(),
            Ok(text) => match toml::from_str::<Self>(&text) {
                Ok(c) => return (c.migrate_map_marks(), None),
                Err(e) => match e.span() {
                    Some(span) => format!("line {}: {}", text[..span.start].matches('\n').count() + 1, e.message()),
                    None => e.message().to_string(),
                },
            },
        };
        (Self::default(), Some(Self::keep_aside(path, &error)))
    }

    /// Move the unusable file at `path` aside, and say so, with `error`.
    fn keep_aside(path: &Path, error: &str) -> String {
        let kept = path.with_extension("toml.broken");
        match std::fs::rename(path, &kept) {
            Ok(()) => format!(
                "Looting Glass couldn't read its settings ({error}), so it started with the defaults. Your file is kept \
                 as {}: fix it, rename it back to config.toml and restart, or set things again in Settings.",
                kept.display()
            ),
            Err(rename) => format!(
                "Looting Glass couldn't read its settings ({error}), so it started with the defaults, and couldn't \
                 keep the file aside ({rename}). Copy {} somewhere safe before saving Settings.",
                path.display()
            ),
        }
    }

    /// Change the live config, then save it off the async runtime and the Qt thread: saving is
    /// file I/O, and the lock isn't held for it. Saves run one at a time and each writes the config
    /// as it is by its turn, so a later change can't be overwritten by an earlier save. Returns the
    /// changed config, or why it couldn't be saved (the change stays in use either way).
    pub async fn update(change: impl FnOnce(&mut Config)) -> anyhow::Result<Arc<Config>> {
        let cfg = LIVE.update(change);
        tokio::task::spawn_blocking(|| Self::save_current(Self::current)).await??;
        Ok(cfg)
    }

    /// The config in use now, which stays as it is while the reader holds it.
    pub fn current() -> Arc<Config> {
        LIVE.get()
    }

    /// Use and save the config the Settings window sends back, saved here and now: the player
    /// pressed Save and waits for the answer. Returns it as it's used, or why it couldn't be saved.
    pub fn save_edited(edited: Config) -> anyhow::Result<Arc<Config>> {
        Self::use_edited(&LIVE, edited, || Self::save_current(Self::current))
    }

    /// `save_edited` on `live`, saved by `save`. What the window doesn't edit keeps its value from
    /// `live`, taken under the same lock, so a move or a game switch made meanwhile isn't lost. A
    /// failed save puts the old config back: the settings would otherwise be in use, unsaved and
    /// half applied. Unless it was changed meanwhile: that change's own save writes them.
    fn use_edited(live: &Shared<Config>, mut edited: Config, save: impl FnOnce() -> anyhow::Result<()>) -> anyhow::Result<Arc<Config>> {
        let replaced = live.replace(|current| {
            edited.keep_unedited(current);
            edited.chat.assign_ids();
            edited
        });
        let used = replaced.next.clone();
        save().inspect_err(|_| live.undo(replaced))?;
        Ok(used)
    }

    /// Marks from older versions move to their game's `map_check`: 0.9 to 0.11's `[map_check]`
    /// (PoE 1's) and 0.8.0's `[poe1.map_mods]` and `[poe2.map_mods]`. Where a game already has
    /// marks, the newer ones stay.
    fn migrate_map_marks(mut self) -> Self {
        let from_map_check = std::mem::take(&mut self.map_check.old_marks);
        for (game, older) in [(Game::Poe1, Some(from_map_check)), (Game::Poe2, None)] {
            let cfg = self.game_cfg_mut(game);
            let from_map_mods = cfg.map_mods.take();
            if let Some(marks) = [older, from_map_mods].into_iter().flatten().find(|m| !m.is_empty())
                && cfg.map_check.is_empty()
            {
                cfg.map_check = marks;
            }
        }
        self
    }

    /// One-time carry-over of settings from the app's previous names (Loot Lens, Glimmer).
    fn migrate_from_old_names() {
        if Self::path().exists() {
            return;
        }
        let Some(config) = dirs::config_dir() else { return };
        let old = ["lootlens", "glimmer"].map(|d| config.join(d).join("config.toml"));
        if let Some(old) = old.iter().find(|o| o.exists()) {
            let _ = std::fs::create_dir_all(Self::dir());
            if std::fs::copy(old, Self::path()).is_ok() {
                log::info!("migrated settings from {}", old.display());
            }
        }
    }

    fn save(&self) -> anyhow::Result<()> {
        Self::save_current(|| self)
    }

    /// Saves the config `current` returns once it's this save's turn. Saves run one at a time,
    /// so a save started later can't be overwritten by an earlier one that wrote an older config,
    /// and each writes a temporary file renamed into place, so a crash never leaves half a file.
    fn save_current<C: Deref<Target = Config>>(current: impl FnOnce() -> C) -> anyhow::Result<()> {
        static SAVING: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _turn = SAVING.lock().unwrap();
        let text = toml::to_string_pretty(&*current())?;
        std::fs::create_dir_all(Self::dir())?;
        let (path, written) = (Self::path(), Self::path().with_extension("toml.new"));
        std::fs::write(&written, text)?;
        std::fs::rename(&written, &path)?;
        Ok(())
    }

    /// Keeps what the Settings window doesn't edit at its value in `live`: the window sends back
    /// the config as it was when it opened. The overlay is placed by moving it and currency is
    /// pinned in its own window, so a move or a pin made while Settings was open would be lost.
    /// Hyprland's shortcut file and keys, and Windows' keys, are saved on their own, from the
    /// shortcut list.
    pub fn keep_unedited(&mut self, live: &Config) {
        self.overlay = live.overlay.clone();
        #[cfg(target_os = "linux")]
        {
            self.hyprland = live.hyprland.clone();
        }
        #[cfg(windows)]
        {
            self.shortcuts = live.shortcuts.clone();
        }
        for g in Game::ALL {
            self.game_cfg_mut(g).currency_pins = live.game_cfg(g).currency_pins.clone();
        }
    }

    pub fn game_cfg(&self, g: Game) -> &GameConfig {
        match g {
            Game::Poe1 => &self.poe1,
            Game::Poe2 => &self.poe2,
        }
    }
    pub fn game_cfg_mut(&mut self, g: Game) -> &mut GameConfig {
        match g {
            Game::Poe1 => &mut self.poe1,
            Game::Poe2 => &mut self.poe2,
        }
    }
    pub fn league(&self) -> &str {
        &self.game_cfg(self.game).league
    }

    pub fn user_agent(&self) -> String {
        let v = env!("CARGO_PKG_VERSION");
        if self.contact.trim().is_empty() {
            format!("LootingGlass/{v}")
        } else {
            format!("LootingGlass/{v} (contact: {})", self.contact.trim())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_say_who_we_are_and_how_to_reach_the_player_if_they_said() {
        let version = env!("CARGO_PKG_VERSION");
        let with = |contact: &str| Config { contact: contact.into(), ..Config::default() }.user_agent();
        assert_eq!(with(""), format!("LootingGlass/{version}"));
        assert_eq!(with("   "), format!("LootingGlass/{version}"), "blank is none");
        assert_eq!(with(" me@example.com "), format!("LootingGlass/{version} (contact: me@example.com)"));
    }

    #[test]
    fn currency_pins_keep_their_order_and_never_repeat() {
        let mut g = GameConfig::default();
        let pin = |have: &str, want: &str| CurrencyPin { have: have.into(), want: want.into() };
        g.pin_currency(pin("ex", "div"), true);
        g.pin_currency(pin("chaos", "div"), true);
        g.pin_currency(pin("ex", "div"), true);
        assert_eq!(g.currency_pins, [pin("chaos", "div"), pin("ex", "div")], "pinning again moves it to the end, once");
        g.pin_currency(pin("div", "ex"), true);
        assert_eq!(g.currency_pins.len(), 3, "the other way round is another trade");
        g.pin_currency(pin("chaos", "div"), false);
        g.pin_currency(pin("mirror", "div"), false);
        assert_eq!(g.currency_pins, [pin("ex", "div"), pin("div", "ex")]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn saving_settings_keeps_the_hyprland_shortcuts_saved_meanwhile() {
        let mut live = Config::default();
        live.hyprland.file = Some("/home/me/.config/hypr/lootingglass.conf".into());
        live.hyprland.keys.set("price-check", "Ctrl+F".into());
        let mut saved = Config::default();
        saved.keep_unedited(&live);
        assert_eq!(saved.hyprland, live.hyprland);
    }

    #[cfg(windows)]
    #[test]
    fn saving_settings_keeps_the_windows_shortcuts_saved_meanwhile() {
        let mut live = Config::default();
        live.shortcuts.set("price-check", "Alt+L".into());
        let mut saved = Config::default();
        saved.keep_unedited(&live);
        assert_eq!(saved.shortcuts, live.shortcuts);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn hyprland_shortcuts_stay_out_of_the_file_until_set_up() {
        assert!(!toml::to_string(&Config::default()).unwrap().contains("hyprland"));
        let mut c = Config::default();
        c.hyprland.file = Some("/home/me/.config/hypr/lootingglass.lua".into());
        c.hyprland.keys.set("hideout", "F5".into());
        let text = toml::to_string_pretty(&c).unwrap();
        assert!(text.contains("[hyprland]\nfile = \"/home/me/.config/hypr/lootingglass.lua\""), "{text}");
        assert_eq!(toml::from_str::<Config>(&text).unwrap().hyprland, c.hyprland);
    }

    #[test]
    fn saving_settings_keeps_pins_and_the_overlay_made_meanwhile() {
        let opened = Config::default();
        let mut live = Config::default();
        live.poe2.currency_pins = vec![CurrencyPin { have: "ex".into(), want: "div".into() }];
        live.overlay.margin_top = 300;
        let mut saved = Config { contact: "me".into(), ..opened };
        saved.keep_unedited(&live);
        assert_eq!(saved.poe2.currency_pins, live.poe2.currency_pins);
        assert_eq!(saved.overlay.margin_top, 300);
        assert_eq!(saved.contact, "me", "what the window edits is saved");
    }

    #[test]
    fn saved_settings_are_used_from_then_on() {
        let live = Shared::new(Config::default());
        live.update(|c| c.overlay.margin_top = 300);
        let edited = Config { contact: "me".into(), ..Config::default() };
        let saved = Config::use_edited(&live, edited, || Ok(())).unwrap();
        assert_eq!((saved.contact.as_str(), saved.overlay.margin_top), ("me", 300), "the overlay moved meanwhile stays");
        assert_eq!(live.get().contact, "me");
    }

    #[test]
    fn settings_that_couldnt_be_saved_are_put_back() {
        let live = Shared::new(Config::default());
        let edited = Config { contact: "me".into(), ..Config::default() };
        let failed = Config::use_edited(&live, edited, || anyhow::bail!("disk full"));
        assert_eq!(failed.unwrap_err().to_string(), "disk full");
        assert_eq!(live.get().contact, "", "not in use unsaved and half applied");
    }

    #[test]
    fn games_go_by_the_names_the_config_and_qml_use() {
        assert_eq!(Game::ALL.map(Game::name), ["poe1", "poe2"]);
        assert_eq!(serde_json::to_string(&Game::Poe2).unwrap(), r#""poe2""#);
        assert_eq!(toml::from_str::<Config>("game = \"poe2\"\n").unwrap().game, Game::Poe2);
    }

    #[test]
    fn listing_statuses_read_and_write_by_name() {
        for status in ListingStatus::ALL {
            let saved = toml::to_string(&Config { trade: TradeConfig { status, ..TradeConfig::default() }, ..Config::default() }).unwrap();
            assert!(saved.contains(&format!("status = \"{}\"", status.name())), "{saved}");
            assert_eq!(toml::from_str::<Config>(&saved).unwrap().trade.status, status);
        }
    }

    #[test]
    fn a_saved_online_reads_as_instant_buyout() {
        let c: Config = toml::from_str("[trade]\nstatus = \"online\"\nstat_tolerance = 10\n").unwrap();
        assert_eq!((c.trade.status, c.trade.stat_tolerance), (ListingStatus::Securable, 10));
    }

    #[test]
    fn a_status_this_version_doesnt_know_reads_as_the_default_and_the_rest_stays() {
        let c: Config = toml::from_str("[trade]\nstatus = \"instant\"\nstat_tolerance = 10\n").unwrap();
        assert_eq!((c.trade.status, c.trade.stat_tolerance), (ListingStatus::Securable, 10));
        let saved: Config = serde_json::from_str(r#"{"trade": {"status": "instant", "stat_tolerance": 10}}"#).unwrap();
        assert_eq!((saved.trade.status, saved.trade.stat_tolerance), (ListingStatus::Securable, 10), "from Settings too");
    }

    #[test]
    fn partial_config_fills_in_defaults() {
        let c: Config = toml::from_str("game = \"poe2\"\n[poe2]\nleague = \"Dawn\"\n").unwrap();
        assert_eq!(c.game, Game::Poe2);
        assert_eq!(c.league(), "Dawn");
        assert_eq!(c.poe1.league, "Standard");
        assert_eq!(c.trade.stat_tolerance, 20);
        assert!(!c.trade.min_from_tier);
        assert!(!c.trade.min_only, "stat filters get a max by default");
        assert!(c.trade.auto_search, "a check searches by itself by default");
        assert_eq!(c.overlay.width, 380);
        assert!(c.updates.check);
        assert!(c.map_check.enabled, "map check is on by default");
        let off: Config = toml::from_str("[map_check]\nenabled = false\n").unwrap();
        assert!(!off.map_check.enabled);
        assert_eq!(c.poe1.league, "Standard");
        let off: Config = toml::from_str("[updates]\ncheck = false\n").unwrap();
        assert!(!off.updates.check);
    }

    /// A folder of its own under the system's temporary folder, for a test's files.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lootingglass-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_broken_config_is_kept_aside_and_the_player_told() {
        let dir = scratch("broken-config");
        let path = dir.join("config.toml");
        std::fs::write(&path, "game = \"poe2\"\n[trade\nmax_results = 7\n").unwrap();
        let (cfg, problem) = Config::load_from(&path);
        assert_eq!(cfg.game, Config::default().game, "defaults until it's fixed");
        let kept = dir.join("config.toml.broken");
        assert!(std::fs::read_to_string(&kept).unwrap().contains("max_results = 7"), "the player's settings aren't lost");
        assert!(!path.exists(), "the next save writes a fresh file beside it");
        let problem = problem.expect("the player is told");
        assert!(problem.starts_with("Looting Glass couldn't read its settings"), "{problem}");
        assert!(problem.contains(&kept.display().to_string()), "and where the old file is: {problem}");
        assert!(problem.contains("(line 2: "), "and which line to fix: {problem}");
        assert!(problem.contains("rename it back to config.toml"), "{problem}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_config_that_cant_be_read_is_kept_aside_too() {
        let dir = scratch("unreadable-config");
        let path = dir.join("config.toml");
        std::fs::write(&path, b"game = \"poe2\"\n# \xff\xfe\n").unwrap();
        let (_, problem) = Config::load_from(&path);
        assert!(problem.is_some() && dir.join("config.toml.broken").exists(), "not UTF-8: not overwritten either");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_good_or_missing_config_loads_without_a_word() {
        let dir = scratch("good-config");
        let path = dir.join("config.toml");
        assert_eq!(Config::load_from(&path).1, None, "a first start has no file yet");
        std::fs::write(&path, "game = \"poe2\"\n").unwrap();
        let (cfg, problem) = Config::load_from(&path);
        assert_eq!((cfg.game, problem), (Game::Poe2, None));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn hand_added_chat_commands_get_their_own_ids() {
        let mut c: Config = toml::from_str("[[chat.commands]]\nline = \"/afk\"\n[[chat.commands]]\nline = \"/dnd\"\n").unwrap();
        assert!(c.chat.assign_ids(), "something to save");
        let ids: Vec<&str> = c.chat.commands.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["chat-1", "chat-2"]);
        assert!(!c.chat.assign_ids(), "nothing more to do");
    }

    #[test]
    fn own_chat_command_ids_are_never_reused() {
        let added = |line: &str| OwnCommand { id: String::new(), line: line.into() };
        let mut chat = ChatConfig { commands: vec![added("/afk"), added("/dnd"), added("  ")], last_id: 0 };
        chat.assign_ids();
        let ids = |chat: &ChatConfig| chat.commands.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&chat), ["chat-1", "chat-2"], "an empty one is dropped");
        chat.commands.retain(|c| c.id != "chat-2");
        chat.commands.push(added("/played"));
        chat.assign_ids();
        assert_eq!(ids(&chat), ["chat-1", "chat-3"], "chat-2's key may still be bound somewhere");
        let saved: Config = toml::from_str(&toml::to_string(&Config { chat, ..Config::default() }).unwrap()).unwrap();
        assert_eq!(saved.chat.last_id, 3);
    }

    #[test]
    fn hotkeys_by_shortcut_id_with_defaults() {
        let old: ShortcutsConfig = toml::from_str("price_check = \"Ctrl+F\"\nitem_info = \"\"\n").unwrap();
        assert_eq!(old.keys("price-check", Some("CTRL+D")), "Ctrl+F", "0.11's field names still read");
        assert_eq!(old.keys("item-info", None), "", "unassigned on purpose");
        assert_eq!(old.keys("currency", Some("CTRL+SHIFT+D")), "Ctrl+Shift+D", "not listed: its default");
        assert_eq!(old.keys("hideout", None), "");
        let own: ShortcutsConfig = toml::from_str("chat-1 = \"Ctrl+F6\"\n").unwrap();
        let saved: ShortcutsConfig = toml::from_str(&toml::to_string(&own).unwrap()).unwrap();
        assert_eq!(saved.keys("chat-1", None), "Ctrl+F6", "a chat command's keys by its id, through a save");
    }

    #[test]
    fn map_marks_are_kept_per_game() {
        let c: Config =
            toml::from_str("[map_check]\nenabled = true\n[poe1.map_check]\ndeadly = [\"a\"]\n[poe2.map_check]\nannoying = [\"b\"]\n")
                .unwrap();
        let c = c.migrate_map_marks();
        assert_eq!((c.poe1.map_check.deadly.clone(), c.poe2.map_check.annoying.clone()), (vec!["a".to_string()], vec!["b".to_string()]));
        assert!(c.poe1.map_check.annoying.is_empty() && c.poe2.map_check.deadly.is_empty());
    }

    #[test]
    fn map_marks_from_older_versions_move_to_their_game() {
        // 0.9–0.11 kept PoE 1's marks in [map_check].
        let c: Config = toml::from_str("[map_check]\nenabled = false\ndeadly = [\"Monsters reflect #% of Elemental Damage\"]\n").unwrap();
        let c = c.migrate_map_marks();
        assert_eq!(c.poe1.map_check.deadly, vec!["Monsters reflect #% of Elemental Damage"]);
        assert!(!c.map_check.enabled, "the switch stays where it was");
        let saved: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert!(saved.map_check.old_marks.is_empty(), "[map_check] marks aren't written back");
        // 0.8.0 kept them per game, in [poe1.map_mods] and [poe2.map_mods].
        let c: Config = toml::from_str("[poe1.map_mods]\ndeadly = [\"x\"]\n[poe2.map_mods]\nannoying = [\"y\"]\n").unwrap();
        let c = c.migrate_map_marks();
        assert_eq!((c.poe1.map_check.deadly.clone(), c.poe2.map_check.annoying.clone()), (vec!["x".to_string()], vec!["y".to_string()]));
        let saved = toml::to_string(&c).unwrap();
        assert!(
            !saved.contains("map_mods") && !saved.contains("[map_check]\nenabled = true\ndeadly"),
            "old keys aren't written back: {saved}"
        );
        // Newer marks win over older ones.
        let c: Config = toml::from_str("[map_check]\ndeadly = [\"old\"]\n[poe1.map_check]\ndeadly = [\"new\"]\n").unwrap();
        assert_eq!(c.migrate_map_marks().poe1.map_check.deadly, vec!["new"]);
    }

    #[test]
    fn appearance_defaults_and_parses() {
        let old: Config = toml::from_str("game = \"poe1\"\n").unwrap();
        let expected = if cfg!(windows) { ("looting-glass", ColorMode::Dark) } else { ("system", ColorMode::System) };
        assert_eq!((old.appearance.theme.as_str(), old.appearance.mode), expected, "configs from before themes");
        let c: Config =
            toml::from_str("[appearance]\ntheme = \"custom\"\nmode = \"light\"\ncolors = \"lg1:1a1a24,8859a4,8859a4\"\n").unwrap();
        assert_eq!(c.appearance.theme, "custom");
        assert_eq!(c.appearance.mode, ColorMode::Light);
        assert_eq!(c.appearance.colors, "lg1:1a1a24,8859a4,8859a4");
        // An unknown mode keeps the rest of the config.
        let typo: Config = toml::from_str("game = \"poe2\"\n[appearance]\nmode = \"auto\"\n").unwrap();
        assert_eq!((typo.game, typo.appearance.mode), (Game::Poe2, ColorMode::System));
        let from_qml: AppearanceConfig = serde_json::from_str(r#"{"theme":"frost","mode":"dark","colors":""}"#).unwrap();
        assert_eq!(from_qml.mode, ColorMode::Dark);
    }

    #[test]
    fn text_size_defaults_to_the_desktops_font_and_parses() {
        let old: Config = toml::from_str("[appearance]\ntheme = \"system\"\n").unwrap();
        assert_eq!(old.appearance.text_size, TextSize::Medium, "configs from before text sizes");
        for (name, size) in
            [("small", TextSize::Small), ("medium", TextSize::Medium), ("large", TextSize::Large), ("extra-large", TextSize::ExtraLarge)]
        {
            let c: Config = toml::from_str(&format!("[appearance]\ntext_size = \"{name}\"\n")).unwrap();
            assert_eq!(c.appearance.text_size, size, "{name}");
        }
        // An unknown size keeps the rest of the config.
        let typo: Config = toml::from_str("game = \"poe2\"\n[appearance]\ntext_size = \"huge\"\n").unwrap();
        assert_eq!((typo.game, typo.appearance.text_size), (Game::Poe2, TextSize::Medium));
        let from_qml: AppearanceConfig =
            serde_json::from_str(r#"{"theme":"system","mode":"system","colors":"","text_size":"extra-large"}"#).unwrap();
        assert_eq!(from_qml.text_size, TextSize::ExtraLarge);
    }

    #[test]
    fn tray_click_keeps_opening_the_currency_window_until_chosen() {
        let old: Config = toml::from_str("game = \"poe1\"\n").unwrap();
        assert_eq!(old.tray.click, TrayClick::Currency, "configs from before the choice");
        let c: Config = toml::from_str("[tray]\nclick = \"manual-check\"\n").unwrap();
        assert_eq!(c.tray.click, TrayClick::ManualCheck);
        // An unknown window keeps the rest of the config.
        let typo: Config = toml::from_str("game = \"poe2\"\n[tray]\nclick = \"manual\"\n").unwrap();
        assert_eq!((typo.game, typo.tray.click), (Game::Poe2, TrayClick::Currency));
        let saved = toml::to_string(&Config { tray: TrayConfig { click: TrayClick::Settings }, ..Config::default() }).unwrap();
        assert!(saved.contains("[tray]\nclick = \"settings\"\n"), "{saved}");
    }

    #[test]
    fn config_round_trips_through_toml() {
        let c = Config { game: Game::Poe2, trade: TradeConfig { max_results: 7, ..TradeConfig::default() }, ..Config::default() };
        let back: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.game, Game::Poe2);
        assert_eq!(back.trade.max_results, 7);
    }

    #[test]
    fn trade_site_links_open_each_games_own_site() {
        assert_eq!(Game::Poe1.web_search("Standard", "abc"), "https://www.pathofexile.com/trade/search/Standard/abc");
        assert_eq!(Game::Poe1.web_exchange("Standard", "abc"), "https://www.pathofexile.com/trade/exchange/Standard/abc");
        assert_eq!(
            Game::Poe2.web_search("Conquerors of Wraeclast", "abc"),
            "https://pathofexile2.com/trade/search/poe2/Conquerors%20of%20Wraeclast/abc"
        );
        assert_eq!(
            Game::Poe2.web_exchange("Conquerors of Wraeclast", "abc"),
            "https://pathofexile2.com/trade/exchange/poe2/Conquerors%20of%20Wraeclast/abc"
        );
    }
}

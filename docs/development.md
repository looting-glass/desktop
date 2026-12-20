# Development

Looting Glass is written in Rust with a Qt 6 / QML interface, joined by
[cxx-qt](https://github.com/KDAB/cxx-qt). [Install](install.md#from-source) lists what a build
needs. [Contributing](../CONTRIBUTING.md) says how to propose a change, and
[`AGENTS.md`](../AGENTS.md) has the project's conventions.

## Build and test

```bash
cargo build
cargo test
cargo fmt
```

`cargo fmt` formats the code to `rustfmt.toml`; CI checks it.

Each module's unit tests sit in its `mod tests`, on real item text from `dev/*.txt` and canned
API replies from `src/mock.rs`. How QML components respond to clicks and typing is tested with
Qt Quick Test in `tests/qml`, off screen. Their runner registers the app's image providers
(`cpp/bundled_svgs.h`, `cpp/item_icons.h`), which Qt's `qmltestrunner` can't, so it is built with
CMake first:

```bash
cmake -S tests/qml -B target/qmltests
cmake --build target/qmltests
QT_QPA_PLATFORM=offscreen target/qmltests/qmltests
```

The tests run without the app, so `tests/qml/imports` stands in for its `dev.lootingglass` module:
a `Backend` with only the properties the tested components read.

On Windows, `tests/windows_shortcuts` presses the price check's shortcut end to end: a stand-in
game window (the game's window class and title, copying `dev/boots-poe2.txt` on Ctrl+C) is moved
the way a player moves windows, and each scenario expects the overlay after Ctrl+D. It is a crate
of its own that runs the app's debug build. The scenarios press keys on the desktop and replace
Looting Glass's config, so they refuse to run outside GitHub Actions; CI's `windows-shortcuts` job
runs them with:

```bash
cargo build
cargo test --manifest-path tests/windows_shortcuts/Cargo.toml --target-dir target/windows_shortcuts -- --test-threads=1
```

The release automation's scripts and the dev tools in `dev/` have their own tests:

```bash
python3 -m unittest discover --start-directory .github/scripts
python3 -m unittest discover --start-directory dev
```

The "Supported desktops" table in [Desktops](desktops.md) is rendered from the desktops listed in
`src/platform/linux/desktops.rs` and what Looting Glass picks on each. `cargo test` fails when the
committed table no longer matches; after changing a provider or that list, regenerate it with:

```bash
LOOTINGGLASS_UPDATE_DOCS=1 cargo test desktops_table
```

## Running without the game

These environment variables let you work on Looting Glass without Path of Exile running, and
without hitting the trade API's rate limits on every run:

| Variable | Effect |
|---|---|
| `LOOTINGGLASS_DEMO=dev/boots.txt` | Price-checks an item text file at start-up instead of waiting for the hotkey. |
| `LOOTINGGLASS_GAME=poe2` | Forces the game for this run, such as for `dev/boots-poe2.txt`. |
| `LOOTINGGLASS_MOCK=1` | Uses canned API replies from `src/mock.rs`: no network. |
| `LOOTINGGLASS_MOCK_UPDATE=1` | With `LOOTINGGLASS_MOCK`, also fakes a newer release, to work on the update UI. |
| `LOOTINGGLASS_HTTP_CACHE=<dir>` | Records real API replies once and replays them on later runs. |
| `LOOTINGGLASS_SNAPSHOT=<dir>` | Saves screenshots of the overlay, the overlay with its first listing's item open, the manual check, the currency window and the settings, the source of `docs/screenshots`, then quits. A picture that doesn't come out is named on stderr, and the run exits with an error. |
| `LOOTINGGLASS_MEASURE=dev/boots.txt` | Measures memory and speed while price checking the file's text, prints them and exits (see below). |

For example:

```bash
LOOTINGGLASS_DEMO=dev/boots.txt cargo run
LOOTINGGLASS_GAME=poe2 LOOTINGGLASS_DEMO=dev/boots-poe2.txt cargo run
LOOTINGGLASS_MOCK=1 LOOTINGGLASS_DEMO=dev/boots.txt cargo run
LOOTINGGLASS_HTTP_CACHE=/tmp/lg-cache LOOTINGGLASS_DEMO=dev/boots.txt cargo run
LOOTINGGLASS_SNAPSHOT=/tmp/shots LOOTINGGLASS_DEMO=dev/boots.txt cargo run
```

A run with `LOOTINGGLASS_DEMO`, `LOOTINGGLASS_SNAPSHOT` or `LOOTINGGLASS_MEASURE` runs beside
the copy in your tray: it takes neither the instance lock nor the global shortcuts, so the tray's
copy keeps its shortcuts while it runs and after it exits. Without one of those three, a run is a
normal start, and exits if Looting Glass is already running.

## Measuring memory and speed

Looting Glass spends nearly all its time in the tray, so its idle memory matters, and the price
check's overlay has to show fast. To measure both:

```bash
python3 dev/measure.py
```

It builds the release binary and runs it a few times with mock replies and default settings.
Each run settles, price checks `dev/boots.txt`, hides the overlay again, opens Settings and the
manual check, and reports:

- start-up time, until the overlay, tray and desktop integration are ready;
- the time from the price check to the overlay's first frame, and to its first frame with the
  result. It starts with the item text in hand, as after the game copied it: copying from the
  game takes as long as the game does, and a measuring run has no game;
- memory idle, with the overlay open, and after it's hidden: total (PSS on Linux, the working set
  on Windows) and private;
- the time from opening Settings, and the manual check, to its first frame. Both are created the
  first time they're opened, so these are the first open's times.

`--repeat 200` price checks the item 200 more times per run, opening the first listing's item
pane in each, sampling private memory after each, and fits a straight line through the samples
(leaving out the first few checks, which still fill caches): the growth per check and how well
the line fits (R², 1 is a perfect line). A steady
climb with a good fit is memory that grows with use; a slope near zero, or a poor fit, is noise.
A second line fits the later half of the checks alone: a leak climbs there as fast as before,
while a cache that fills up slows down.

`--real <dir>` uses real trade API and poe.ninja replies instead of mock ones: the first run
records them in `<dir>` (a search, a fetch or two, the trade site's stat and base lists, and the
league lists Settings loads), and later runs replay them, so measuring again costs no requests;
when it has to record, that first run is extra and left out of the medians.

`--offscreen` draws into memory instead of on the screen (Linux): no windows appear, so it can
run while you work, but memory leaves out what the compositor holds for the windows. It suits
comparing two builds; the numbers for the docs come from runs on the screen. CI's Windows job
runs the script on every pull request and puts the table in the run's summary.

The overlay reports its own frames and its hiding, so "hidden" is certain, and a run fails if
the overlay hides early. A frame counts when Qt hands it to the compositor. The script prints
the medians as a table: put the before and after tables in any PR that changes memory use or
speed. Without `--offscreen`, every run opens real windows on your screen and its overlay takes
the keyboard while it's open, as the real one does: start it when you can leave the desktop
alone.

### What holds the memory

`measure.py` says how much memory there is; heaptrack says who asked for it, by call stack.
Record a measuring run, which quits by itself after its sequence:

```bash
cargo build --release
LOOTINGGLASS_MOCK=1 LOOTINGGLASS_MEASURE=dev/boots.txt XDG_CONFIG_HOME=$(mktemp -d) \
  QT_QPA_PLATFORM=offscreen LOOTINGGLASS_ALLOW_X11=1 \
  heaptrack --record-only -o /tmp/lootingglass target/release/lootingglass
heaptrack_gui /tmp/lootingglass.zst
```

`heaptrack_gui` (or `heaptrack_print` in a terminal) shows the heap at its peak and what was still
allocated when the run ended, from Qt, the fonts and Rust alike. Rust's frames show with their
mangled names (`_RNv…lootingglass…`). heaptrack sees only the heap: shared libraries, the data
they relocate at load time, and thread stacks are in `/proc/<pid>/smaps` instead, where
`Private_Dirty` is the memory only this process holds and can't drop. Loading a library shows
there, not in heaptrack: an image format plugin Qt never uses costs memory without one heap
allocation.

## Source layout

| Path | What |
|---|---|
| `src/item.rs` | Parser for the game's Ctrl+C item text |
| `src/trade.rs` | Trade API client (`/api/trade` and `/api/trade2`), stat matching, filters |
| `src/ninja.rs` | poe.ninja prices for stackables |
| `src/market/` | Currency window: GGG's Currency Exchange history, trade routes, item names and search |
| `src/market_bridge.rs` | cxx-qt `Market` object the currency window binds to |
| `src/update.rs` | Update check (GitHub releases) and self-update per install type |
| `src/platform/` | Desktop integration: hotkeys, copying the item, focus, tray |
| `src/platform/linux/` | Linux backend: portals, data-control clipboard, virtual keyboard, KWin, Hyprland, Sway and Umbriel IPC, SNI tray |
| `src/platform/windows.rs` | Windows backend (experimental): RegisterHotKey, SendInput, Win32 clipboard |
| `src/theme/` | Themes: presets, palettes worked out from three colours, theme codes |
| `src/bridge.rs` | cxx-qt `Backend` object the QML binds to |
| `src/listings_model.rs` | cxx-qt `Listings` list model of the overlay's listings |
| `src/shortcut_rows_model.rs`, `src/chat_commands_model.rs`, `src/tray_clicks_model.rs` | cxx-qt list models of *Settings → Shortcuts*: the shortcuts, the own chat commands being edited, and the windows a click on the tray icon can open |
| `src/pinned_trades_model.rs`, `src/checked_route_model.rs`, `src/item_search_model.rs` | cxx-qt list models of the currency window: the pinned trades, the route last checked on the exchange, and each item picker's search results |
| `src/list_model.rs` | What every list model shares: role values and the safe row-notification wrappers |
| `qml/` | Overlay, manual check, currency and settings views |
| `cpp/main.cpp` | Small Qt bootstrap: Breeze or Fusion style, the tray on Windows, loading the QML |
| `cpp/*overlay*` | The overlay's window: a layer-shell surface on Wayland, otherwise a tool window |
| `cpp/bundled_svgs.*`, `cpp/item_icons.*` | Image providers for the bundled icons and GGG's item icons, so Qt loads no image plugins it doesn't need |
| `docs/` | This documentation, also published on the website |

## Currency names

GGG's Currency Exchange history names items by their game data path
(`Metadata/Items/Currency/CurrencyModValues` is a Divine Orb) and GGG publishes no names for
them, so `src/market/names-poe1.tsv` and `names-poe2.tsv` come from RePoE's export of the game
data. When a league adds currency, regenerate them:

```bash
python3 dev/exchange_names.py
```

## Porting

Everything outside `src/platform/` and the platform `#ifdef`s in `cpp/` is
platform-independent, and the QML uses only Qt Quick Controls (no KDE libraries) with bundled
fallback icons. A new OS needs a module implementing the `Platform` trait in
`src/platform/mod.rs`, which the compiler checks; `src/platform/windows.rs` is the smallest
example. New Linux desktops are covered by [Desktops](desktops.md).

Windows code can't be built on Linux. To build any branch for both platforms, run the Build
workflow by hand and download the packages from the run's artifacts:

```bash
gh workflow run build.yml --ref <branch>
```

## Making a release

Releases are planned with milestones: one milestone is one release, and closing it releases it.

1. Changes land on `main` as squash-merged PRs with
   [Conventional Commit](https://www.conventionalcommits.org) titles. Nothing is released yet.
2. The issues that should ship together go into a milestone named after the version, such as
   `0.11` (released as 0.11.0) or `0.10.1`.
3. When they're done, close the milestone. The [Release workflow](../.github/workflows/release.yml)
   then:
   - bumps the version in `Cargo.toml`, adds the release notes to `CHANGELOG.md` and tags the
     result `vX.Y.Z` on `main`. The notes list the `feat`, `fix` and `perf` commits since the
     last release; `docs`, `ci`, `chore` and `refactor` commits aren't listed.
   - builds the Linux tarball and the Windows installer and zip, each with a SHA-256 checksum
     ([Build workflow](../.github/workflows/build.yml)).
   - creates the GitHub release with those downloads attached. It's published only after they're
     uploaded, so the update check and the website never see a release without its downloads.
   - updates the Arch package in `packaging/aur` to the new version, after checking that it
     builds from the published download.
   - starts the website's deploy, so the site shows the new release right away.

A milestone with open issues left isn't released: the run stops and says so. Close or move them,
then reopen and close the milestone. If the build or the release step fails, re-run the failed
jobs of the Release run. To release without a milestone, such as a quick fix:

```bash
gh workflow run release.yml -f version=0.10.1
```


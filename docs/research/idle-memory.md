# Idle memory: where it goes and what would lower it

Research notes, December 2026, on `main` at 61af1eb (0.12.0 + fixes), release build, Qt 6.12.1, Arch/CachyOS,
KDE Plasma. Not a user guide page: it isn't listed in `docs/README.md`.

## Summary

The "63 MB idle" is the PSS that `dev/measure.py` reports. It measures the same off screen:
**61 to 67 MB PSS** across runs, out of **108 MB RSS**. About 92 MB of the RSS is file-backed
(shared libraries and the binary, mostly shared with other processes and reclaimable without
swap). The memory that only this process holds and that can't be dropped (anonymous, private
dirty) is **22 MB**.

Idle in the tray, before any price check, with the default System theme (Breeze), off screen,
in MB (median of runs; `Private` is clean + dirty, as `measure.py` counts it):

| What | RSS | PSS | Private dirty / anonymous |
|---|---:|---:|---:|
| Qt libraries (`libQt6*`, 60 libs) | 33.7 | 12.0 | 2.1 |
| Other shared libraries (154 libs, half of them pulled in by image format plugins) | 36.0 | 15.3 | 3.0 |
| Qt plugins and QML modules (styles, image formats, Kirigami) | 4.8 | 4.4 | 0.6 |
| The `lootingglass` binary (text, rodata) | 12.0 | 12.0 | 0.7 |
| malloc heap (main `brk` heap 7.2 + the QML loader thread's arena 6.2) | 13.4 | 13.4 | 13.4 |
| Other anonymous memory (thread stacks, small mmaps) | 1.5 | 1.5 | 1.5 |
| QML JavaScript heap (`memfd:JSGCHeap`) and other shm | 1.1 | 1.1 | 1.1 |
| Fonts, fontconfig caches, locale, QML disk cache | 4.5 | 1.3 | 0.3 |
| **Total** | **108** | **61–67** | **22** |

The malloc heap holds about 10 MB of live allocations (heaptrack): 8.2 MB is the QML engine
(type registrations, property caches, compiled units, the overlay's objects and bindings), 1.7 MB
fontconfig/FreeType/HarfBuzz, 0.6 MB KDE's icon theme config, and **under 0.1 MB is Rust** (tokio,
config, the app's state). Rust's caches are empty until the first price check.

After one price check and hiding the overlay, memory stays higher: +8 to 9 MB RSS, +5.5 MB
anonymous (the main heap grows from 7.2 to 11.7 MB: the overlay's filled-in content).

Recommendations, by expected saving against effort:

| # | Change | Saves at idle (measured off screen) | Effort |
|---|---|---|---|
| 1 | Load icons through a `QQuickImageProvider` instead of file URLs, so Qt Quick never instantiates every installed image format plugin | **10–12 MB PSS, 13 MB RSS, 2 MB anonymous, 79 fewer libraries** (KDE systems with kimageformats) | Medium |
| 2 | Size-optimised release profile (`lto`, `codegen-units = 1`, `opt-level = "s"`, `panic = "abort"`) | **3.3 MB RSS/PSS** (binary text 14.4 → 6.5 MB) | Trivial |
| 3 | Default Linux to an app theme (Fusion) instead of System (Breeze) | **8–9 MB PSS, 13 MB RSS, 2–4 MB anonymous**; Settings opens in 28 ms instead of 60 | Trivial, but a product decision |
| 4 | Create the QML engine and overlay on first use instead of at start | ~35 MB PSS until the first check; **nothing after it** | Medium–high |
| 5 | Split into a Rust-only tray/shortcut process and a Qt UI process that exits when idle | Idle drops to an estimated 3–6 MB PSS (not measured) | High |

1–3 together measured **46 MB PSS / 84 MB RSS / 17.5 MB anonymous** off screen (1 and 3
measured together; 2 measured separately and adds on top). Getting to "barely anything" needs 5:
inside one process, a Qt Quick scene that has been loaded once can't be given back (see
[Tearing down after hiding](#tearing-down-after-hiding)).

Not worth doing, measured or checked: `malloc_trim`, `M_ARENA_MAX`, fewer tokio threads,
`QQuickWindow::releaseResources`, `QQmlEngine::trimComponentCache`/`collectGarbage`, pixmap cache
limits. Details below.

## How it was measured

- Every number comes from the release build (`cargo build --release`, the binary `dev/measure.py`
  runs); no debug build was measured. The smaps-dumping variant was the same source and release
  profile plus the throwaway sampling patch; the size-optimised variant is the release profile
  with the overrides named in section 2. The binary was run with `LOOTINGGLASS_MEASURE=dev/boots.txt LOOTINGGLASS_MOCK=1
  QT_QPA_PLATFORM=offscreen`, `WAYLAND_DISPLAY`/`DISPLAY` unset, under `dbus-run-session` (a
  private session bus, so no tray icon, portal session or notification reached the desktop),
  empty `XDG_CONFIG_HOME`/`XDG_STATE_HOME` (default settings). No network: mock replies only.
- A throwaway patch (reverted) copied `/proc/self/smaps` at each of `measure.rs`'s samples, so
  "idle" is exactly `measure.rs`'s idle point (3 s after start-up), and another exited there for
  heaptrack (`heaptrack --record-only`, then `heaptrack_print --flamegraph-cost-type leaked`: what
  is still allocated at that moment).
- Each mapping in smaps was put in one category by its path (script in the session's scratch
  directory; not kept).
- Levers that need no code change were run as variants: `LOOTINGGLASS_FUSION=1`,
  `GLIBC_TUNABLES=glibc.malloc.arena_max=1`, a `malloc_trim(0)` before each sample, and a
  `qt.conf` beside the binary pointing `Plugins` at a copy of `/usr/lib/qt6/plugins` whose
  `imageformats/` held only `libqsvg.so`. Each variant ran twice.
- A 60-line C++ Qt program (QApplication, optionally a `QQmlApplicationEngine` loading a Window
  with a few Controls and an SVG icon, optionally deleting the engine again) gave the framework's
  floor.
- The tray instance already running on the maintainer's desktop (on screen, Wayland, 3 h 22 min
  up) was read once from `/proc/<pid>/smaps` for comparison; nothing was sent to it.

### What the numbers mean

From the kernel's `proc(5)` documentation of `/proc/<pid>/smaps`
([docs.kernel.org/filesystems/proc.html](https://docs.kernel.org/filesystems/proc.html), section
"/proc/<pid>/smaps"):

- **RSS** counts every resident page mapped, including pages shared with other processes.
- **PSS** divides each shared page by the number of processes mapping it, so it is this process's
  fair share. It moves with what other processes have mapped: the same binary measured 61 to
  75 MB PSS between runs as the maintainer's own tray instance and Plasma mapped or dropped the
  same libraries. Compare levers on RSS, library count and anonymous memory, not PSS alone.
- **Private_Clean** pages are file-backed and unmodified: the kernel can drop them under pressure
  and read them back from disk. `measure.rs` counts them as private, so its "private" (51 MB) is
  more than the 22 MB that really can't be dropped.
- **Private_Dirty / Anonymous** is heap, stacks and relocated library data: it only leaves RAM
  by swapping.

The live tray instance shows what the kernel does with this over time: after 3 h it had
**12 MB PSS resident and 31 MB in swap** (almost all of its anonymous memory, and on this machine
swap is zram, so those pages still take compressed RAM). The fresh-start number is the worst
case; an idle process's anonymous pages get compressed away, and its clean library pages dropped.

### Off screen vs. Wayland

Off screen there is no Wayland connection and no compositor buffers. The on-screen instance maps
259 libraries (Wayland client, EGL/GLX dispatch, `libQt6WaylandClient`, …) against 214 off screen;
those are shared and mostly clean. The app already draws with Qt Quick's software renderer on
Linux (`src/renderer.rs`), so no GPU driver (Mesa's `libgallium`, NVIDIA) is loaded and no GPU
memory is held: the on-screen instance had no `/dev/dri` mappings. Its shm buffers after hiding
were 0.1 MB resident, so the overlay's buffers are not kept while hidden. The off-screen idle
numbers are therefore a fair stand-in for the on-screen idle, minus a few MB of shared Wayland
libraries.

## Findings and levers

### 1. Every installed image format plugin is loaded at start-up

At start, Looting Glass loads **all 36 image format plugins** in `/usr/lib/qt6/plugins/imageformats`
(Qt's own plus KDE's 26 `kimg_*`) and the codec libraries they link: libheif, libx265, libde265,
rav1e, aom, dav1d, SVT-AV1, openh264, x264, libjxl, OpenEXR, libraw, Qt PDF and more. None is
ever used: the app shows SVG icons and PNG item icons.

**Why.** gdb with `catch load kimg_` stops in this stack on the main thread, during
`engine.load()` in `cpp/main.cpp`:

```
QFactoryLoader::instance(int)
QImageReader::supportedImageFormats()
QQuickPixmap::load(...)
QQuickImageBase::loadPixmap(...)
QQuickIconImage::load()        <- an icon.source in OverlayHeader.qml
QQmlApplicationEngine::load(...)
lootingglass_qt_main
```

In Qt Quick's pixmap cache, loading any local, `qrc:` or network image evaluates
`backendSupport()->hasOpenGL`
([qquickpixmapcache.cpp:1642](https://github.com/qt/qtdeclarative/blob/v6.12.1/src/quick/util/qquickpixmapcache.cpp#L1642),
also lines 703 and 1060). `backendSupport()` is a global static whose constructor also builds
the list of file suffixes for loading images named without a suffix, by calling
`QImageReader::supportedImageFormats()` (lines 560–578, used by `existingImageFileForPath` at
580). That function instantiates every plugin to ask it whether it can read
([qimagereaderwriterhelpers.cpp:23–43](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/image/qimagereaderwriterhelpers.cpp#L23),
`loader->instance(i)` for each plugin, called from `supportedImageFormats` at line 85). Once
loaded, Qt's plugin loader keeps the libraries for the life of the process. A plain
`QImageReader` on a file with a suffix only instantiates the plugin registered for that suffix
([qimagereader.cpp, `createReadHandlerHelper` from line 143](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/image/qimagereader.cpp#L143)).

Theme icons go the same way: `QQuickIconImage::load` turns a theme icon into a file URL and loads
it with `QQuickImage::load()`
([qquickiconimage.cpp:48–70](https://github.com/qt/qtdeclarative/blob/v6.12.1/src/quickcontrolsimpl/qquickiconimage.cpp#L48)).
Image provider URLs (`image://…`) are handled before any of these lines
(`createPixmapDataSync`, line 1562 onwards, returns from its provider branch; the threaded
reader's provider branch in `processJob` doesn't touch `backendSupport` either).

**Cost.** With only `libqsvg.so` available (the `qt.conf` variant), idle: RSS 108 → 95 MB,
PSS 65 → 54 MB, anonymous 22 → 19.7 MB, 214 → 135 libraries. On a desktop without KDE's
kimageformats the cost is smaller. On Windows it is small already: `build.yml` ships only
windeployqt's plugins and `qsvg.dll`.

**Change.** Serve the app's icons from a `QQuickImageProvider`
([QQuickImageProvider docs](https://doc.qt.io/qt-6/qquickimageprovider.html)): bundled SVGs
rendered with `QSvgRenderer` or `QIcon` at the requested size, theme icons (`desktopIcons`) with
`QIcon::fromTheme(name).pixmap(size)`, which reads the file with its suffix and so loads only the
SVG plugin. QML then says `icon.source: "image://icons/settings"` instead of
`"icons/settings.svg"` (about a dozen places plus `IconImage`/`Image` uses), with the name choice
(theme icon or bundled fallback) moving into the provider, one place instead of an `icon.name`
and `icon.source` pair per button. The GGG item icons in the currency window are network images
and would load every plugin the first time that window opens; a second provider (or the same
one) can decode them with `QImageReader` given the format explicitly. It fits the structure
rules: one provider class in its own file, registered once in `cpp/main.cpp` like the network
access manager factory.

Trade-offs: none at runtime (the provider's images are cached like any other, per the same
docs). Verify with `gdb -ex 'catch load kimg_'` that nothing else (the Breeze style, Kirigami)
triggers the load. The underlying Qt behaviour is worth a bug report: `BackendSupport` could
compute its suffix list only when a suffix-less file is actually looked up.

### 2. The binary is larger than it needs to be

The release binary is 29.6 MB with 14.4 MB of `.text`; at idle 12 MB of it is resident (clean,
private: no other process maps it). `Cargo.toml` has no `[profile.release]`. Built with
`CARGO_PROFILE_RELEASE_LTO=fat CODEGEN_UNITS=1 OPT_LEVEL=s PANIC=abort`: `.text` 6.5 MB,
`.gcc_except_table` 1.1 MB → 30 kB, sections total 21.5 → 10.7 MB, and **idle RSS of the binary
12.1 → 8.8 MB** (both runs). Start-up and check times in the measuring run didn't change
(150 ms, 3 ms / 33 ms). Build time went from 30 s to 1 min 43 s for a full release build.

These pages are clean and the kernel drops them under pressure (the live instance had 2.8 MB of
its binary resident after 3 h), so the saving is mostly in fresh-start numbers and download
size. `panic = "abort"` turns a panic in a background task into a crash instead of a logged
error; check that nothing relies on `catch_unwind` (cxx's FFI catches panics at the boundary
and aborts in either case). Measure `opt-level = 3` with LTO too before choosing: `s` may cost
parsing speed that the mock run doesn't show.

### 3. The System theme loads KDE's style stack

With the default System theme, the Breeze style (`org.kde.desktop`) brings Kirigami, KF6
IconThemes, ColorScheme, Sonnet and more: 26 more libraries than Fusion, and KDE's icon theme
config on the heap (0.6 MB). Fusion variant (`LOOTINGGLASS_FUSION=1`), idle: RSS 108 → 96 MB,
PSS 65 → 56 MB, anonymous 22 → 19.5 MB. Opening Settings took 28 ms instead of 60, the manual
check 29 instead of 76.

This is a choice between matching the desktop and memory, not a fix. Windows already defaults
to the dark Looting Glass theme (`AGENTS.md`, Platforms). If the maintainer wants the smaller
default on Linux too, it's the default value in `src/theme/`; the System theme stays available.

### 4. Creating the QML scene on first use

The overlay window, its whole tree and the QML engine are created at start
(`engine.load(Main.qml)` in `cpp/main.cpp`), although most of the time nothing is shown. The
floor program shows what that costs: a QApplication alone is 7.0 MB PSS / 3.7 MB anonymous; with
an empty `QQmlApplicationEngine` 9.8 / 4.9; with a hidden Fusion window of a few Controls
45 / 16 (38 / 16 with Breeze's style plugin failing to load, 34 / 14 without image plugins).

Deferring `engine.load` until the first price check or window would save tens of MB **only until
then**: after the first check the process is back where it is now (see the next section). It
costs the first check the engine and overlay load (start-up is 150–250 ms off screen today) and
needs restructuring: the `Backend` singleton is created by the QML engine, and
`start_background` (tray, shortcuts, update check) starts from it, so the Rust side would need
to start without QML. Worth it only as a step towards 5.

### Tearing down after hiding

The floor program loaded the window, then deleted the whole engine: anonymous memory went
16.2 → 15.5 MB, and with `malloc_trim(0)` → 14.8. **Of the 11 MB the scene added, about 1.4 MB
came back.** The rest stays because it isn't owned by the engine: libraries and plugins stay
loaded, QML type registrations and property caches for C++ types live in Qt's global
`QQmlMetaType` registry, and freed heap is fragmented around what's still live.

So unloading windows (`Loader { active: false }` in `LazyWindow.qml` after a window closes, or
deleting the overlay) is not a memory lever for an idle process; freed memory is reused by the
next check rather than returned. `QQmlEngine::trimComponentCache()` only drops metadata of
components with no instances ([docs](https://doc.qt.io/qt-6/qqmlengine.html#trimComponentCache)),
and the overlay is always instantiated. `QQuickWindow::releaseResources()` releases scene graph
caches such as pipelines, shaders and image data
([docs](https://doc.qt.io/qt-6/qquickwindow.html#releaseResources)); with the software renderer
there are no GPU resources, and the hidden overlay's buffers are already gone (above).

### 5. A Rust-only tray process with a disposable UI process

The only way to make idle cost "barely anything" is for the idle process not to contain Qt
Quick at all. On Linux, everything that has to run while idle is already Rust: the SNI tray
(`ksni`), the global shortcuts (portal / KWin / Hyprland / Sway IPC), the clipboard
(`wl-clipboard-rs`), the update check and the rate limiter. A split would keep those in a small
process and start the Qt UI as a child when there is something to show, which exits after some
minutes hidden.

- Saves: idle would be a tokio runtime, zbus connections and the reqwest client. Not measured;
  estimated 3–6 MB PSS from the Rust heap at idle (under 0.1 MB) plus libc and the runtime's
  threads, against today's 61–67.
- Costs: a first check after the UI exited pays a Qt process start and QML load (today's
  start-up, 150–250 ms off screen, more on screen) on top of the copy from the game; the overlay
  has to take keyboard focus as a newly started process; Windows needs a Rust tray instead of
  `QSystemTrayIcon` (`cpp/main.cpp`); an IPC channel between the two; config shared between them.
  It changes nothing about GGG's rules: the same key press sends the same one game command and
  the same requests.
- Fits the structure rules if the split is along existing seams: `platform/` and the decision
  modules in the tray process, the bridge and list models in the UI process.

### Not worth doing

- **`malloc_trim(0)`** (trims all arenas, glibc ≥ 2.8;
  [malloc_trim(3)](https://man7.org/linux/man-pages/man3/malloc_trim.3.html)): no change
  measured in the app (anonymous 21.8 vs. 21.8–23.6 MB), 0.7 MB in the floor program. There is
  little free memory to give back: live heap ~10 MB of 13.4 MB resident.
- **`M_ARENA_MAX` / `glibc.malloc.arena_max=1`**
  ([mallopt(3)](https://man7.org/linux/man-pages/man3/mallopt.3.html),
  [glibc tunables](https://sourceware.org/glibc/manual/latest/html_node/Memory-Allocation-Tunables.html)):
  21.7 MB anonymous against 21.9 MB. The second arena is the QML loader thread's (6.2 MB, the
  type compilation); with one arena the same data sits in the main heap. The Rust threads
  allocate almost nothing.
- **Fewer tokio worker threads / `current_thread`**: the runtime has 2 workers
  (`src/main.rs`, `worker_threads(2)`;
  [tokio `Builder::worker_threads`](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.worker_threads)).
  Their stacks are reserved address space, resident only as far as used: the live instance's
  2 MB and 8 MB stack mappings had 0–12 kB resident. Tokio's own heap at idle: 21 kB.
- **Pixmap caches**: `QPixmapCache`'s 10 MB default is a ceiling, not an allocation
  ([docs](https://doc.qt.io/qt-6/qpixmapcache.html#cacheLimit)), and the icons are a few kB each.
- **Rust caches**: empty at idle. After use they hold the trade site's stat and base lists
  (kept for the run, `src/trade/mod.rs` `DATA`), poe.ninja tables (15 minutes,
  `src/ninja.rs`) and the exchange history's latest hour (`src/market/history.rs`). The mock
  replies have 237 stats where the real list has thousands, so their real size is unmeasured;
  `measure.py --real <dir>` would show it (that records real replies once, so it needs the
  maintainer's go-ahead).
- **Transparent huge pages**: this system has THP set to `always`; one run had a 2 MB huge page
  in the heap. Noise, not a lever.
- **libcrypto, libcurl and friends**: linked by Arch's `libQt6Core`/`libQt6Network`, not by the
  app; shared with every Qt process.

## Raw numbers

Idle (`measure.rs`'s idle sample), off screen, MB, two runs each:

| Variant | RSS | PSS | Anonymous | Libraries |
|---|---:|---:|---:|---:|
| As shipped (System theme, Breeze) | 108.1–108.9 | 64.9–67.7 | 21.9–23.6 | 214 |
| `malloc_trim(0)` before sampling | 107.6–107.8 | 64.2–66.0 | 21.8 | 214 |
| `arena_max=1` | 107.5–107.9 | 64.2–66.0 | 21.7 | 214 |
| `arena_max=1` + trim | 107.0–107.5 | 64.2–64.9 | 21.5 | 214 |
| Fusion | 95.7–95.9 | 55.8–57.7 | 19.5 | 188 |
| Only the SVG image plugin | 95.1 | 53.3–55.0 | 19.6–19.7 | 135 |
| Only the SVG image plugin + Fusion | 83.5–83.7 | 45.1–46.7 | 17.5 | 107 |

After one price check, overlay hidden again: as shipped 116.8–117.3 RSS / 73.2–75.1 PSS /
27.7 anonymous; SVG only + Fusion 90.8–91.1 / 51.8–53.3 / 21.4–21.7.

Size-optimised binary (measured separately, `measure.rs` idle): binary RSS 8.7–8.8 MB against
12.1–12.2 MB.

Floor program (QApplication, offscreen, software renderer):

| State | RSS | PSS | Anonymous | Libraries |
|---|---:|---:|---:|---:|
| QApplication only | 31.9 | 7.0 | 3.7 | 81 |
| + empty QQmlApplicationEngine | 36.2 | 9.8 | 4.9 | 81 |
| + hidden window with Controls (Fusion) | 81.4 | 45.0 | 16.2 | 177 |
| engine deleted | 81.1 | 44.5 | 15.5 | 177 |
| engine deleted + `malloc_trim(0)` | 80.4 | 43.8 | 14.8 | 177 |
| hidden window, Fusion, only the SVG image plugin | 68.6 | 33.8 | 14.2 | 96 |

Live tray instance (on screen, Wayland, 3 h 22 min up, System theme): RSS 43.6 MB, PSS 12.1 MB,
private dirty 4.4 MB, swap 31.1 MB (zram), 12 threads, 259 libraries.

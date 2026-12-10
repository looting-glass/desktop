# Looting Glass: notes for agents

Looting Glass is a native (Rust + Qt 6/QML) price checker for Path of Exile 1 and 2. `README.md`
is the short overview for GitHub visitors, `docs/` is the user guide (with the source layout and
dev commands in `docs/development.md`), and this file holds the conventions that aren't written
down anywhere else.

## Git

- **GitHub Flow**: `main` is always releasable; work happens on short-lived branches named
  after the change type (`feat/…`, `fix/…`, `ci/…`, `docs/…`) and lands through a PR that is
  **squash-merged**. Changes that don't touch the program or its builds (docs, `AGENTS.md`)
  are committed straight to `main` as a `docs:` commit instead.
- Commit messages and PR titles use **Conventional Commits** (`feat(windows): …`, `fix: …`,
  `ci: …`, `docs: …`). The PR title becomes the squash commit on `main` and drives releases.
- Releases are planned with **milestones**: one milestone is one release, named after its
  version (`0.11` releases 0.11.0), and features and fixes collect on `main` until it's done.
  Closing the milestone starts the Release workflow (`release.yml`): it bumps the version in
  `Cargo.toml`, adds the notes (the `feat`/`fix`/`perf` commits since the last tag) to
  `CHANGELOG.md`, tags `vX.Y.Z`, builds the Linux and Windows downloads, creates the GitHub
  release with them attached, updates the Arch package (`packaging/aur`) and refreshes the
  website. Leave the version, changelog and Arch package to it, and close a milestone only when
  the maintainer says it's time for a release. If a build fails, re-run the failed jobs of the
  Release run.
- What users need to know beyond a commit title, such as a setting their existing config keeps
  at its old value, goes in the PR that needs it, under `## Unreleased` at the top of
  `CHANGELOG.md` (`### Upgrading` for something to do after updating). The Release workflow puts
  it first in that release's notes.
- The website shows the latest release's changelog and download links, and a daily deploy
  picks up new releases. The Release workflow deploys it right after creating the release
  (needs the `SITE_DEPLOY_TOKEN` secret: a fine-grained token with Actions read/write on
  looting-glass.github.io). If that step was skipped or failed, start
  `gh workflow run Pages --repo looting-glass/looting-glass.github.io` by hand;
  the website's `AGENTS.md` says what to check.
- Commit and push when the maintainer asks; leave changes uncommitted otherwise. Already-pushed
  history stays as it is.

## GGG's rules

Grinding Gear Games set the rules for tools that use their servers or sit beside the game in
their [developer docs](https://www.pathofexile.com/developer/docs) (policy, guidelines, errors,
rate limits), backed by sections 7 and 22 of their
[Terms of Use](https://www.pathofexile.com/legal/terms-of-use-and-privacy-policy). Breaking them
can lose the app its access and can get players' accounts terminated. Check every feature against
them before building it, and when a feature needs more than they allow, ask the maintainer
instead of finding a way around them.

- **One game command per key press.** The game gets input from us only as what a shortcut
  sends: the copy (Ctrl+C) for a price check, one chat line for a chat command (Enter, Ctrl+A,
  Ctrl+V with the line on the clipboard, Enter), or the stash search into the search box the
  player has open (Ctrl+A, Ctrl+V). Once per press, never started by a timer, a file or log change
  or what's on screen, and never several commands chained from one press: a chat line is one line.
  The clipboard is read once for a price check's press, only for the check the user asked for, and
  around a paste only to put the user's own text back.
- **Beside the game, not in it.** We see the game only through what it copies to the clipboard.
  Reading or changing its memory or files is a bannable offence (Terms 7b).
- **Documented endpoints first.** GGG supports only what their
  [API reference](https://www.pathofexile.com/developer/docs/reference) and Data Exports list,
  denies access to other internal website APIs, and forbids reverse-engineering (Terms 7i). The
  trade API (`/api/trade`, `/api/trade2`) isn't in the reference: it's the trade site's own
  backend, which GGG doesn't support and can change or close. Use it the way the trade site
  does for one player's own searches, and add no other undocumented GGG endpoint. When a
  documented API covers a need, use it: the public Currency Exchange history
  (`web.poecdn.com/api/currency-exchange`, PoE 1 and PoE 2) gives hourly exchange rates and
  volumes, so it's fetched at most once per hour.
- **A small, fixed number of requests per user action.** A price check is one search, at most
  two fetches and one exchange request. A new feature states its count per action in its PR,
  sends it only when the user asks, and never fans requests out over a list, a timer or a retry
  loop. Every trade API request goes through `ratelimit.rs`, which follows the limits in each
  reply's headers; GGG changes the limits at will, so nothing hard-codes them. Exceeding them
  often gets the app's access revoked.
- **Every 4xx counts against us.** GGG restricts clients that make many invalid requests
  (any 4xx, including 401, 403 and 429) in a short time. Build only queries the API accepts,
  never retry a 4xx automatically, and decide on the status or error code, not the message text,
  which can change.
- **Say who we are.** Every request to GGG carries `Config::user_agent()`
  (`LootingGlass/<version> (contact: …)`). GGG's `OAuth <client id>/…` form is for registered
  OAuth clients, and we have none. If login is ever added: a desktop app may only be a public
  client (authorization code with PKCE, a `127.0.0.1` redirect, no `service:*` scopes, no
  secrets in the binary), and tokens stay on the user's machine. GGG isn't registering new
  applications at the moment.
- **Clearly not GGG.** Never present the app as made or endorsed by GGG, and use no GGG or game
  logos. The notice that Looting Glass is fan-made and "not affiliated with or endorsed by
  Grinding Gear Games" stays in `README.md` and Settings → About. GGG's IP may not earn money,
  so the app stays free with no paid features or ads.

## Two games, one app

PoE 1 and PoE 2 differ in item text, stat ids and trade API filter groups (`src/item.rs`,
`src/trade.rs`). Scope every parsing or query change to the game it was observed in (gate on
`Game`), and confirm the other game still behaves as before with its `dev/*.txt` samples.

## Platforms

- KDE Plasma (Wayland) is the tested platform; Hyprland, Sway, Umbriel and Windows are
  **experimental**. Keep that label in docs and code comments until someone has run them with
  the game.
- Looks: themes (*Settings → Appearance*, `src/theme/`) pick the colours; `qml/AppTheme.qml`
  applies them to each window. The System theme keeps the desktop's palette: Breeze and the KDE
  colour scheme on KDE. Every other theme uses Qt Quick's Fusion style, because Breeze ignores most
  of an app-set palette; the style is chosen at start, so switching to or from System restarts.
  Windows defaults to the dark Looting Glass theme, which matches the screenshots in
  `docs/screenshots`. QML takes colours from the theme (`theme.danger`, `theme.secondaryText`, …),
  never fixed values or `opacity` on text, so every theme stays readable.
- Desktop-specific code lives in `src/platform/` (contract in `src/platform/mod.rs`) and the
  `#ifdef`s of `cpp/main.cpp`. QML uses only Qt Quick Controls, with bundled fallback icons in
  `qml/icons/`, so it runs on any platform.
- Every PR runs the CI workflow (build + tests on Linux and Windows); keep it green.
- Windows UI: CI's Windows job renders the overlay, manual check and settings on a real Windows
  runner in light and dark mode (artifact `ui-snapshots`; `gh workflow run ci.yml --ref <branch>`
  for any branch). Check it before calling a UI change done on Windows.
- Windows code can't be built locally. Build any branch for both platforms with
  `gh workflow run build.yml --ref <branch>`; the packages appear as run artifacts.

## Code quality

Write idiomatic Rust on the stable toolchain, and make every change testable and robust. New and
changed code meets these; existing code is brought up to them when you touch it.

- **Testable by design.** Put each decision in a plain function that takes what it needs as
  arguments (text, headers, the current time, previous state) and returns a result, with no I/O,
  clock, globals or Qt inside; keep the networking, file and UI code around it thin. That function
  gets unit tests for the normal case and the edge cases (empty, malformed, boundary values).
- **Tests come with the change.** Every new behaviour or fixed bug gets a test in the module's
  `mod tests`, on real game text (`dev/*.txt`) or canned API replies (`src/mock.rs`); how a QML
  component handles clicks, focus and typing gets a Qt Quick Test in `tests/qml`. A change
  that can't be tested that way says why in its PR, and is checked by hand as *Verifying
  changes* describes.
- **Robust at runtime.** Input from the game, the clipboard, the network and files can always be
  wrong: handle it with `Result` and `?`, add `.context(…)` (anyhow) where the error would be
  unclear, and show users a plain-language message. `unwrap`/`expect` only where failure would be
  a bug in our own code (a fixed regex, a poisoned lock), never on outside data. Background tasks
  log errors and keep running.
- **Mindful of memory and resources.** Safe Rust prevents leaks of freed memory and data races;
  what it doesn't prevent is memory and work that pile up in a process running for days in the
  tray. Every cache has a bound or expiry (like poe.ninja's 15 minutes), every spawned task has an
  end (a timeout or a closed channel), and queues stay bounded. Share large data with `Arc` or
  references instead of cloning it. `Box::leak`/`mem::forget` only for true app-lifetime statics.
  Keep blocking work (file I/O, process waits, heavy parsing) off the async runtime and the Qt
  thread (`spawn_blocking`). Memory held on the Qt side (QML objects, the style's caches) is
  invisible to Rust and its tests, so measure it (*Verifying changes*).
- **Stable Rust only**: no nightly features, `unsafe` only for platform FFI (the Windows API) and
  the list models' row notifications, which stay in one file of safe wrappers
  (`docs/adr/0002-unsafe-only-in-the-list-model-glue.md`), each block with a `// SAFETY:` comment
  saying why it's sound. New dependencies only when they save real work, and well maintained.
- **Clean builds.** No new `cargo clippy` warnings and no compiler warnings; `cargo fmt` leaves
  nothing to change; `cargo test` passes.

## Verifying changes

- `cargo test` for the parser and hotkey logic; the Qt Quick Test runner in `tests/qml` for QML
  interaction (`docs/development.md` has the commands).
- `LOOTINGGLASS_DEMO=dev/<item>.txt cargo run` price-checks a sample without the game; add a
  `dev/` sample for any new item type you handle.
- UI changes: compare before/after with `LOOTINGGLASS_SNAPSHOT=<dir>` (writes the
  `docs/screenshots`).
- Changes to anything a price check runs or shows (the check itself, the overlay, the bridge):
  run `python3 dev/measure.py --runs 1 --repeat 200 --offscreen` on `main` and on the branch,
  and put both "per extra check" lines in the PR. Growth that holds its rate in the second half
  is a leak; find and fix it before merging (heaptrack with `--record-only` shows where). Off
  screen, so no windows open on the maintainer's desktop.
- Repeated runs: the trade API rate-limits quickly. For UI work use `LOOTINGGLASS_MOCK=1` (canned
  responses, no network; extend `src/mock.rs` for new items); to replay real data, set
  `LOOTINGGLASS_HTTP_CACHE=<dir>` so replies are recorded once.

## Docs

`docs/` is the user guide, one page per topic, listed in `docs/README.md`. The website renders
those pages at deploy time, so they are the only copy: don't repeat their content in `README.md`
or on the website. It renders them as of the latest release, so the site describes the version
players can install, and a docs change reaches it with the next release (the Release workflow
deploys the site).

- A change to user-facing behaviour (a feature, setting, shortcut, message, install step or
  supported desktop) updates the matching `docs/` page in the same PR, the way UI changes
  regenerate `docs/screenshots`. A new page goes into `docs/README.md` too, in reading order.
- Links between pages are relative (`usage.md#map-check`), so they work on GitHub and the
  website alike. Plain Markdown only: no GitHub-only syntax such as `> [!NOTE]`.

## Screenshots

The website ([looting-glass/looting-glass.github.io](https://github.com/looting-glass/looting-glass.github.io))
uses the same `docs/screenshots` as of the latest release, so new ones reach it with the next
release.
Screenshots come from `LOOTINGGLASS_SNAPSHOT`, cropped to the app with seller names
blurred. Show new screenshots to the maintainer before committing them.

Any change to how the app looks (overlay, settings, manual check) regenerates the affected
`docs/screenshots` in the same PR, so the README and docs always match the app.
They show real listings: record the replies once with `LOOTINGGLASS_HTTP_CACHE` and retake from
the cache.

Desktop screenshots taken while debugging are cropped to the app window and deleted after use:
the desktop can show private chats.

## Agent skills

### Issue tracker

Issues live in this repo's GitHub Issues, in the open milestone; large work is a parent issue with
a sub-issue per slice. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context: `GLOSSARY.md` at the root for the project's terms, `docs/adr/` for the decisions
that shape the code. See `docs/agents/domain.md`.

### Building from an issue

`/implement #<n>` on a fresh branch builds a ticket test-first (`/tdd`) at the seams the ticket
lists, then reviews it (`/code-review`). The seams in a ticket are agreed already: a test at any
other seam needs the maintainer's yes first. Everything in *Code quality* and *Verifying changes*
still applies, and so does *Reviewing before a push*; the ticket says which of the slower checks
(memory, screenshots) it needs.

### Reviewing before a push

Before every push, run all three on everything since `origin/main`, and fix what they find or say
in the PR why a finding was left:

- `/mattpocock-skills:code-review`: the branch against the coding standards and its issue.
- `/rust-review` (`.claude/skills/`): the project's senior Rust review, written as lessons for a
  reader learning Rust.
- `/qt-development-skills:qt-qml-review`: the Qt Group's QML review, from their *Qt Development
  Skills* plugin.

Run each one even when the branch seems not to need it: one with nothing in its language to
review says so and stops.

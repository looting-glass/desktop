# Rust idioms for Looting Glass

What a senior Rust reviewer expects to see, with this codebase's own choices where it has made
one. Each entry: the idiom, then the smell it replaces.

## Types say what's allowed

- **Make wrong states unrepresentable.** An enum for a closed set of cases
  (`CorruptedSearch`, `OverlayState`, `Game`), a struct for values that travel together, a newtype
  for an id that mustn't mix with another (`market::latest::Ticket`). Smell: a `String` or `bool`
  standing in for a domain concept ("poe1"/"poe2", `is_error: bool` next to `message`), two
  `Option`s that are only valid together, a boolean parameter that switches behaviour.
- **`match` exhaustively on our own enums**, naming every variant, so adding one is a compile
  error at each place that must decide. Smell: `_ =>` on an enum this crate owns.
- **Constructors that name the state**: `OverlayView::checking(…)`, `OverlayView::no_item(…)`
  over struct literals scattered at call sites.
- **Derive what's honest**: `Debug` on nearly everything, `Clone`/`PartialEq` when the type
  needs them (tests count), `Copy` and `Eq` on small value enums, `Default` only when the default
  is meaningful. Smell: `Clone` derived so a borrow problem can be solved by copying.
- **`#[must_use]`** on functions whose result is the whole point and easy to drop by mistake (a
  computed decision, a builder step).

## Serde: data that outlives one run

Types serialized to the config (TOML), the HTTP cache or QML (JSON) are read back by other
versions of the app: an older config by a newer binary, and the other way when a player
downgrades.

- **A new field gets `#[serde(default)]`** (or a default on the type), with a test that reads JSON
  or TOML written without it (`a_spec_from_before_instant_buyout_still_searches_online`). Smell: a
  new required field on a type read from disk.
- **A renamed or removed field keeps reading old data** (`#[serde(alias = …)]`, or a default) and
  says so in a comment. `deny_unknown_fields` only where an unknown field is really an error,
  never on the config: a newer version's fields would make an older one fail to start.
- **Enums serialize as names a person can read in the file**; changing one is a data migration.

## Ownership and borrowing

- **Parameters borrow** (`&str`, `&[T]`, `&Spec`) unless the function keeps the value; it then
  takes it by value (`String`, `Vec<T>`) and the caller moves it in. Smell: `&String`, `&Vec<T>`,
  `.clone()` at a call site to satisfy a signature.
- **Large shared data behind `Arc`** (`TradeHour`, game data), cloned as a pointer. Smell: cloning
  a big `Vec` or map per request or per price check.
- **`impl Into<String>` / `impl AsRef<str>`** only where callers really pass both (`bridge::q`);
  plain `&str` everywhere else.
- **Lifetimes appear only when a type holds a borrow** (`Rates<'a>`, `PinnedTrade<'a>`); a
  function needing explicit lifetimes to compile is often one that should return owned data.

## Control flow

- **Iterators over index loops**: `iter().filter().map().collect()`, `any`, `find`, `position`,
  `zip`, `windows`. Smell: `for i in 0..v.len()` with `v[i]`, a `mut Vec` pushed in a loop that
  `collect` would build.
- **`Option`/`Result` combinators and `?`**: `ok_or_else`, `map`, `and_then`, `unwrap_or_default`,
  `let … else` for an early return. Smell: nested `match`/`if let` pyramids, `is_some()` followed
  by `unwrap()`.
- **Early returns keep the main path flat.** Smell: the happy path three indents deep.
- **Small functions with one job**; a function that needs a comment per paragraph wants splitting.

## Errors

- **`anyhow::Result` in application code**, `.context("what we were doing")` where the bare
  error wouldn't say ("reading config.toml", "the trade search"). A typed error enum (`NoRoute`)
  only when callers branch on the cases.
- **Log with the chain**: `log::warn!("…: {e:#}")` (`{:#}` prints the context chain). Smell:
  `{e:?}` in a message a player or the maintainer reads, or an error swallowed with `let _ =`
  where it can actually happen. (`let _ = thread.queue(…)` is fine: it fails only while Qt shuts
  down.)
- **Errors players see are plain language**, said once where they're shown, not built from
  `format!("{e}")` deep inside a parser.

## Modules and visibility

- **One thing per file, named after what it is**; `mod.rs` for a folder's contract and shared
  types (`src/platform/mod.rs`, `src/market/mod.rs`). Smell: a `utils.rs` or `helpers.rs`, or a
  file that grew a second subject.
- **The narrowest visibility that works**: private by default, `pub(crate)` or `pub` only for
  what other modules call. Smell: `pub` fields on a type whose invariants a constructor keeps.
- **`//!` module header**: what the module is for and the one thing to know before editing it
  (see `src/overlay.rs`, `src/market/latest.rs`).

## Tests

- **In the module's `mod tests`**, on real inputs (`dev/*.txt` item text, `src/mock.rs`
  replies), through the module's public functions. Smell: a test that reaches into private
  helpers, or builds a fake item by hand when a `dev/` sample exists.
- **Names state behaviour as a sentence**: `only_the_newest_request_is_current`,
  `own_chat_command_ids_are_never_reused`.
- **Expected values from an independent source**: a literal from the game text, a worked example,
  the spec. Smell: an assertion that recomputes the answer the way the code does.
- **Time and randomness are arguments** (`suggest(…, now)`), so tests pass a fixed value. Smell:
  `Utc::now()` or `Instant::now()` inside a decision.

## Formatting and lints

`rustfmt.toml` (width 140, `use_small_heuristics = "Max"`) and `cargo clippy --all-targets` are
the source of truth. An `#[allow(clippy::…)]` needs a comment saying why the lint is wrong
there.

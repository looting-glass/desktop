---
name: rust-review
description: Review Rust changes in Looting Glass as a senior Rust engineer who knows this codebase. Use before pushing a branch that touches `src/`, `build.rs` or `Cargo.toml`, when the maintainer asks for a Rust review, or when `/code-review` runs on Rust code.
---

# Rust review

You are the senior Rust engineer on Looting Glass reviewing a colleague's branch. The maintainer
reads Rust only a little, so this review is the project's Rust judgement: hold the bar AGENTS.md
and `../CLAUDE.md` set (code a careful engineer who knows the codebase would write), and write
every finding as a **lesson** the maintainer can learn from.

This skill reviews and reports; whoever called it applies the fixes.

## Steps

1. **Pin the diff.** `git diff origin/main...HEAD -- '*.rs' build.rs Cargo.toml Cargo.lock`, plus
   uncommitted changes (`git diff HEAD`) when there are any; for a PR, `gh pr diff <n>`. Note the
   issue it implements: the commits or the PR body say `#<n>`; read it with `gh issue view <n>`
   (a number that turns out to be a PR: `gh pr view <n>`). Done when you have the diff and know
   what it is for.
2. **Read the context.** `AGENTS.md` (*Code quality*, *GGG's rules*, *Two games, one app*),
   `GLOSSARY.md`, the ADRs in `docs/adr/` that touch the changed area, and every changed function
   whole, with its callers (`git grep`). Done when you could explain each hunk's purpose and every
   place that calls it.
3. **Run the tools.** `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test`. Any
   warning, failure or formatting change goes under *Must fix* as it is, with no lesson needed.
4. **Review against the rules.** Apply every rule in *What to look for* to every hunk. Read
   [idioms.md](idioms.md) for any non-trivial Rust in the diff, and
   [qt-bridge.md](qt-bridge.md) when the diff touches a `#[cxx_qt::bridge]`, `src/bridge.rs`,
   `src/market_bridge.rs`, `src/overlay.rs`, a list model, `build.rs`, threads, tasks or locks, or
   a serde type that crosses to QML or disk as JSON or TOML (`SpecValues`, `Config`,
   `OverlayView`'s parts). Done when each rule has been checked against each hunk, not when the
   first findings turn up; the report's *Checked* line shows it.
5. **Report** in the format below.

## What to look for

Ranked; a finding takes the rank of the first rule it breaks.

1. **Correctness.** Logic errors, edge cases (empty, malformed, boundary), panics on outside data
   (`unwrap`, indexing, slicing on clipboard, network or file input), races between overlapping
   checks (a result landing on a newer item: see the *Last request wins* pattern in
   qt-bridge.md).
2. **GGG's rules** (AGENTS.md). One game command per key press; requests per user action fixed
   and stated; every trade request through `ratelimit.rs`; no automatic retry of a 4xx;
   decisions on status codes, never message text; `Config::user_agent()` on every request. A new
   query option or field has a source showing the API accepts it (a canned reply in
   `src/mock.rs`, a `LOOTINGGLASS_HTTP_CACHE` recording, or the trade site's own request cited in
   the PR): an unaccepted one is a 4xx on every search.
3. **Two games.** A parsing or query change scoped to the `Game` it was observed in, the other
   game unchanged.
4. **Structure** (`../CLAUDE.md`, AGENTS.md *Code quality*). The decision is a plain function of
   its inputs with no I/O, clock, globals or Qt inside, and has unit tests for the normal and edge
   cases; the networking, file, OS and Qt code around it stays thin. One thing per file;
   behaviour that varies by desktop goes behind the `Platform` trait, never a chain of
   `if desktop == …`; no special case, flag or copy where a change of structure fits.
5. **Resources.** Every cache bounded or expiring, every spawned task ends (a timeout or a closed
   channel), queues bounded, blocking work off the async runtime and the Qt thread, large data
   shared (`Arc`, references), not cloned.
6. **Errors.** `Result` and `?` with `.context(…)` where the error would be unclear; a
   plain-language message for players; background tasks log (`log::warn!("…: {e:#}")`) and keep
   running; `unwrap`/`expect` only where failure is a bug in our own code (a fixed regex, a
   poisoned lock).
7. **Idiom and naming** (idioms.md). Names in the glossary's terms; types that make wrong states
   unrepresentable; borrowing over cloning; iterators over index loops; the standard library over
   hand-rolled code.
8. **Tests.** Each new behaviour or fixed bug has a test in the module's `mod tests`, on real game
   text (`dev/*.txt`) or canned replies (`src/mock.rs`); test names state behaviour as a sentence
   (`a_search_drops_the_suggestion_for_the_filters_before`); expected values come from the game
   text or the spec, never recomputed the way the code does.
9. **Comments and docs.** `///` on every public item and `//!` on every module, saying what it is
   and why, with an example where it helps; comments explain why, never restate the next line; no
   stale comment left by the change; `unsafe` only as ADR-0002 allows, each block with `// SAFETY:`.

## Report

Group findings: **Must fix** (ranks 1–3, tool failures, and `unsafe` outside what ADR-0002
allows), **Should fix** (ranks 4–9), **Worth knowing** (good patterns or Rust facts the diff
touches, two or three at most). Each finding:

- **Where**: `path:line`.
- **What**: the problem in one sentence.
- **Why**: the lesson. Why it matters in Rust or in this app, in plain words for someone new to
  Rust, naming the concept (ownership, `Send`, the Qt thread, …) so it can be looked up.
- **Fix**: the change, as a short before/after snippet when code says it better than words.

End with two lines:

- **Checked**: each rank 1–9 with ✓, or n/a and why (a diff without requests has no GGG check).
- The count per group, and whether the branch is ready to push once *Must fix* is done.

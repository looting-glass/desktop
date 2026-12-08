# The Qt bridge, threads and tasks

How Rust and Qt meet in Looting Glass, and what to check when a diff touches that seam. The
bridges are `src/bridge.rs` (the `Backend` singleton), `src/market_bridge.rs` (`Market`), and the
list models (ADR-0001); everything else is plain Rust.

## Threads

Three kinds of thread run Rust code:

- **The Qt thread** owns every QObject. Only code running there may touch a `Pin<&mut Backend>`
  or any other bridge object, read its properties or emit its signals.
- **The tokio runtime** (`main::rt()`, two worker threads) runs price checks, requests and file
  saves: `rt().spawn(…)`, `tokio::spawn(…)`.
- **Blocking work** (heavy parsing, file I/O, process waits) runs in `spawn_blocking`, never on a
  tokio worker or the Qt thread.

Rules to check:

- **Back to Qt through the object's thread handle.** Async code gets there with `bridge::ui(|b|
  …)` (the `Backend` handle `Backend::initialize` stores in `UI`) or a handle taken before
  spawning (`let thread = self.qt_thread(); … thread.queue(move |mut m| …)`, as `Market::pin`
  does). Smell: a bridge object, or anything holding one, moved into a spawned task.
- **Nothing slow inside a queued closure**: it runs on the Qt thread and freezes every window.
  Compute in the task, queue only the setters.
- **Closures sent across threads are `Send + 'static`**: they own what they use (`move`), with
  large data in an `Arc`.
- **Locks are held briefly and never across `.await`** (a `std::sync::Mutex` guard alive across an
  await blocks a worker and can deadlock). `lock().unwrap()` is accepted: a poisoned lock is a bug.

## Patterns already in the code

- **One view, set whole.** The overlay shows `OverlayView` (`src/overlay_view.rs`); every change
  goes through `overlay::show_if` / `update_if`, which change the view and set all of it on the
  `Backend` on the Qt thread. The setters skip unchanged values, so QML hears only what changed.
  Smell: a new code path that sets one overlay property directly, leaving the rest from the
  previous item.
- **Last request wins.** Overlapping price checks and conversions carry a `Ticket`
  (`src/market/latest.rs`); a result applies only if its ticket is still current, checked on the
  Qt thread (`check::update_if`). Smell: an async result written to the UI without that check.
- **Decisions apart from the bridge.** Bridge methods (`#[qinvokable]`) parse their arguments,
  call a plain function, and set the result. Smell: rules, string formatting or branching on
  game data inside a bridge method or a queued closure, where `cargo test` can't reach them.
- **Strings across the bridge** go through `bridge::q` (to `QString`) and `.to_string()` (from
  it). JSON text is for single values only (config, theme preview, map check); lists are models
  (ADR-0001).

## List models (ADR-0001, ADR-0002)

A list QML shows is a cxx-qt `QAbstractListModel` singleton (`#[base = QAbstractListModel]`,
`#[qml_element]`, `#[qml_singleton]`), one per list in its own file, registered in `build.rs`'s
`.files([…])` and declared in `main.rs`. The cxx-qt 0.10 example to follow is
`examples/qml_features/rust/src/custom_base_class.rs` in KDAB/cxx-qt at `v0.10.0`. The base class
is declared once, in `list_model.rs`'s bridge, and each model's bridge refers to it
(`type QAbstractListModel = crate::list_model::qobject::QAbstractListModel;`): cxx-qt names the
casts it generates for a C++ class after the class alone, so declaring it in two bridges fails to
link.

A list each instance of a QML component keeps for itself (each item picker's `ItemSearch`) is the
one kind that isn't a singleton: a plain `#[qml_element]` that QML makes per instance, filled by an
invokable on the Qt thread when QML asks, so it needs no `ModelThread` and no `Initialize`.

- **Reaching the model from Rust.** QML creates a singleton the first time it's used, so the
  model's `Initialize` stores its `qt_thread()` in its `ModelThread` (as `Backend` does for `UI`)
  and loads the state shown at that moment, queued (`ModelThread::store_and_load`): QML can make
  the model while that state's lock is held, and taking it again on the Qt thread hangs or
  panics. Rust code updates the model by queuing on that handle, from the same place that
  changes the state it shows (for the listings, where `overlay.rs` sets the view), so the model
  can't drift from its source. Smell: an `Initialize` that locks shared state directly.
- **Row notifications only through the wrappers** in `src/list_model.rs`: each begin is paired
  with its end in one safe function, around a change to the rows that matches what it announces
  (a reset replaces the whole list; an insert at `i` adds exactly the rows announced). Smell: an
  `unsafe` block anywhere else, a begin without its end on every path, or the data changed outside
  the begin/end pair.
- **The smallest notification that's true**: `dataChanged` for one edited row, insert/remove for
  added or removed rows, a reset only when the whole list is replaced. A list whose rows are
  edited gets `update_rows` (`list_model!(…, edited in place)`), which works out the change with
  `RowsChange::between`. A reset where a row change would do throws away the delegates and the
  focus the model exists to keep.
- **Roles** are named after the fields QML read before (`price`, `seller`, …), declared once
  (`role_names`), and `data` returns an empty `QVariant` for an unknown role or a row out of
  range, never panics. A row count QML needs is a `count` property on the model, kept in step with
  the rows (`QAbstractListModel` has no `count` of its own; the QML stand-in's `ListModel` does,
  so a test on the stand-in would pass while the app breaks).
- **What a row shows and what an edit does** are plain functions with `cargo test` (ADR-0003); the
  model type only maps them to roles and notifications.

## Tasks and resources

- Every `spawn` ends: a request has a timeout, a loop ends when its channel closes. Smell: a
  `loop {}` with no exit, a task that waits on something nobody sends.
- Channels and queues are bounded (`async_channel::bounded(QUEUED_EVENTS)`). Smell: `unbounded`.
- A cache has a bound or an expiry (poe.ninja's 15 minutes, the exchange history's hour).

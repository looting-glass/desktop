---
status: accepted, being implemented in #179
---

# Lists cross the bridge as Rust list models

Lists that QML shows and edits (the listings, the spec's filters, the shortcut rows) are Rust
`QAbstractListModel`s made with cxx-qt, one model per list in its own file. They used to cross as
JSON text in `QString` properties that QML parsed into plain arrays. That rebuilt every row on each
change, losing focus, hover and scroll, and edits needed hand-kept revision counters, which go
stale silently when one is missed. A model tells QML which rows changed, so delegates survive and
bindings follow the data. Settled in #179.

What a row shows and what an edit does stay plain Rust functions with unit tests; a model type only
adapts them to Qt roles and row notifications. Single values (config, the theme preview, the map
check) can stay JSON: they have no rows to keep. Neither have the short lists inside such a value
that QML only shows and that are replaced with it, like the item pane header's properties and
sockets; the pane's mod lines, as many as the item has mods, are a model.

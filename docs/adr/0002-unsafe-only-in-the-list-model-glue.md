---
status: accepted, being implemented in #179
---

# `unsafe` in the list-model glue, and nowhere else outside platform FFI

cxx-qt 0.10 exposes `QAbstractListModel`'s row notifications (`begin_insert_rows`,
`end_reset_model`, …) only as `unsafe` inherited methods, because a begin without its matching end,
or rows that don't match the data, leaves Qt's views in an undefined state. We allow `unsafe` for
them, but in one file that wraps each begin/end pair in a safe function, with a `// SAFETY:`
comment on each block; models call only those wrappers. Every other `unsafe` stays limited to
platform FFI (the Windows API), as AGENTS.md says. The alternative, keeping lists as JSON, is what
ADR-0001 replaces.

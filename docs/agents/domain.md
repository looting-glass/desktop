# Domain docs

How the engineering skills should use this repo's domain documentation.

## Before exploring, read these

- **`GLOSSARY.md`** at the repo root: the project's terms. Use them in test names, issue titles
  and identifiers.
- **`docs/adr/`**: the decisions that shape the code. Read the ones that touch the area you're
  about to work in.
- **`AGENTS.md`**: the conventions, code-quality rules and GGG's rules every change follows.

This repo is single-context: one glossary, one `docs/adr/`. Neither `docs/agents/` nor
`docs/adr/` is part of the user guide; the website renders only the pages `docs/README.md` lists.

## Use the glossary's vocabulary

When your output names a domain concept, use the term as `GLOSSARY.md` defines it, and not the
synonyms it lists under _Avoid_. If the concept you need isn't there, either you're inventing
language the project doesn't use (reconsider) or there's a real gap (add the term in the same
change).

## Flag ADR conflicts

If your output contradicts an ADR, say so explicitly rather than silently overriding it:

> _Contradicts ADR-0002 (unsafe only in the list-model glue), but worth reopening because…_

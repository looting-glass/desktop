# Issue tracker: GitHub

Issues and specs for this repo live as GitHub issues in `looting-glass/desktop`. Use the `gh` CLI
for all operations; it infers the repo from the clone.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..." --milestone <open milestone>`.
  Use a heredoc for multi-line bodies. Every issue goes in the open milestone (`gh api
  repos/looting-glass/desktop/milestones --jq '.[].title'`); never create a new one.
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,milestone,comments`.
- **List issues**: `gh issue list --state open --milestone <milestone> --json number,title,labels`.
- **Sub-issues**: a large piece of work is a parent issue with one sub-issue per slice:
  `gh issue edit <parent> --add-sub-issue <child>`. The child's body starts with `Part of #<parent>`.
- **Blocking**: a ticket that needs another one first says `Blocked by: #<n>` on its first line,
  and the edge is added with `gh api --method POST
  repos/looting-glass/desktop/issues/<child>/dependencies/blocked_by -F issue_id=<blocker database
  id>` (the database id is `gh api repos/looting-glass/desktop/issues/<n> --jq .id`).
- **Comment**: `gh issue comment <number> --body "..."`
- **Close**: a PR closes its issue with `Closes #<n>` in its body; close by hand only for work that
  needed no PR: `gh issue close <number> --comment "..."`.

## Before `/implement`

`/implement` commits to the branch it finds. Start it on a branch named after the change type
(`feat/…`, `fix/…`, `refactor/…`, `test/…`), never on `main`, and open the PR afterwards as
AGENTS.md describes (Conventional Commit title, the milestone, `Closes #<n>`).

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature
requests; `/triage` reads this flag.)_

GitHub shares one number space across issues and PRs, so a bare `#42` may be either: resolve with
`gh pr view 42` and fall back to `gh issue view 42`.

## When a skill says "publish to the issue tracker"

Create a GitHub issue, in the open milestone.

## When a skill says "fetch the relevant ticket"

Read it as in **Read an issue** above, and its parent's body too when it starts with `Part of #`.

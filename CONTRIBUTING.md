# Contributing to Looting Glass

Thanks for helping. Bug reports, testing on a desktop we haven't tried and code are all welcome.

## Releases and `main`

Players install a release: the downloads on the
[releases page](https://github.com/looting-glass/desktop/releases), or a source checkout of the
latest release tag ([Install](docs/install.md#from-source)). `main` is where development happens.
It always builds and passes the tests, but between releases it can hold unfinished work, so start
your changes from `main` and don't hand it to players.

## Reporting a bug

[Open an issue](https://github.com/looting-glass/desktop/issues) with the debug output,
your desktop and how you installed Looting Glass; [Troubleshooting](docs/troubleshooting.md#something-else)
says how to get the output. If it's about one item, paste the item's text (Ctrl+C in game).
Hyprland, Sway, Umbriel and Windows are experimental, so a report that something works there
helps too.

## Changing the code

For anything bigger than a small fix, open an issue first, so we can agree on the approach before
you spend time on it.

1. Fork the repository and branch from `main`, named after the kind of change: `feat/…`, `fix/…`,
   `docs/…`.
2. Build and test as [Development](docs/development.md) describes. You can work without the game
   or the trade site: `LOOTINGGLASS_MOCK=1` uses canned replies.
3. Add tests with the change: unit tests in the module's `mod tests`, on real item text from
   `dev/*.txt` where it applies.
4. Run `cargo fmt` and `cargo test`, and leave no new `cargo clippy` warnings.
5. Update the matching page in `docs/` when what users see changes, and the affected
   `docs/screenshots` when the app looks different.
6. Open a pull request with a [Conventional Commit](https://www.conventionalcommits.org) title,
   such as `fix(hyprland): …` or `feat: …`. It's squash-merged, so the title becomes the commit
   on `main` and, for a feature or fix, its line in the release notes.

CI builds and tests every pull request on Linux and Windows.

## Rules from Grinding Gear Games

Looting Glass talks to GGG's servers and runs beside their game, so it follows
[their rules for tools](https://www.pathofexile.com/developer/docs). In short: one game command
per key press, nothing that reads or changes the game's memory or files, a small fixed number of
trade requests per user action, and no GGG branding. Breaking these can get the app's access
revoked and players' accounts banned, so a change that needs more than they allow is discussed in
an issue first. [GGG's rules](AGENTS.md#gggs-rules) has the details.

## More about the project

- [`AGENTS.md`](AGENTS.md): the project's conventions for code, tests, docs and git, written for
  people and coding agents alike.
- [`GLOSSARY.md`](GLOSSARY.md): the terms used across the code and docs.
- [`docs/adr/`](docs/adr): the decisions that shape the code, and why.

## License

Looting Glass is licensed under the [GNU General Public License v3.0 or later](LICENSE.md). By
contributing, you agree that your contribution is licensed the same way.

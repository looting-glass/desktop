# Troubleshooting

## The overlay has a title bar or isn't on top

On Linux, Looting Glass has to run as a native Wayland client to use layer-shell for the overlay.
It overrides `QT_QPA_PLATFORM=xcb` for itself, unless you start it with
`LOOTINGGLASS_ALLOW_X11=1`: then the overlay is a frameless window that asks to stay on top,
which the desktop may not keep above a fullscreen game.

On Windows, switch the game to **windowed fullscreen** (borderless). Windows can't draw the
overlay above a game in exclusive fullscreen.

## The windows draw wrongly on Linux

On Linux, Looting Glass draws its windows on the CPU rather than the GPU: they're simple panels,
and it uses about a third less memory while it waits in the tray, and opens the overlay faster. If
something draws wrongly on your system, start it on the GPU instead, and please report it:

```bash
QT_QUICK_BACKEND=rhi lootingglass
```

## "Nothing was copied"

Make sure the cursor is over an item in the game. On KDE, also check that you allowed keyboard control when
Plasma asked: Looting Glass needs it to press Ctrl+C in the game. To ask again, delete
`~/.local/state/lootingglass/remote-desktop.token` and restart Looting Glass.

## "Rate limit: waiting …" or "Trade site busy"

GGG limits how often an IP address may search the trade site (about 5 searches per 10 seconds,
with longer limits on top), and locks you out for longer each time you go over. Looting Glass
reads those limits from every reply and paces its requests to stay one under them:

- When only a couple of searches are left, the overlay's footer says so.
- A short wait is sat out.
- A longer one shows "Trade site busy, try again in Ns" instead of sending.

Other trade tools on the same connection count towards the same limits.

## Windows says "Windows protected your PC"

The downloads aren't code-signed yet. Click *More info → Run anyway*.

## "Settings reset to the defaults"

Looting Glass couldn't read `config.toml`, usually after a hand edit with a typo. It started with the
default settings and kept your file beside it as `config.toml.broken`, in the folder *Settings →
About* names. Fix the line the notification mentions and rename the file back to `config.toml`, or
set things again in Settings.

## Something else

[Open an issue](https://github.com/looting-glass/desktop/issues) with what happened, your desktop
or Windows version, how you installed Looting Glass, and its log.

Looting Glass writes its log to `lootingglass.log`, in the same folder as `config.toml`
(`~/.config/lootingglass`, or `%APPDATA%\lootingglass` on Windows). *Settings → About → Open log
folder* opens it. The log before it is kept beside it as `lootingglass.previous.log`: the run
before, or the start of this run if it went on long enough to start a fresh log. If something went
wrong and you restarted since, attach that one too. Look through it before you
attach it: it names your league, the kind of items you checked and some of their mods, and
folders with your user name in them.

For more detail, run Looting Glass from a terminal with debug output:

```bash
RUST_LOG=lootingglass=debug QT_FORCE_STDERR_LOGGING=1 lootingglass
```

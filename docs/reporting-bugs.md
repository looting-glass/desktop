# Reporting a bug

Something went wrong, and [Troubleshooting](troubleshooting.md) didn't cover it? Please tell us.
A report with the log attached is usually enough to find the cause without asking you again.

## 1. Find the log

Looting Glass writes what it does to a file called `lootingglass.log`. The easiest way to find it:

1. Open *Settings…* from the Looting Glass icon in the tray (on Windows, the icon by the clock;
   click the small arrow there if you don't see it).
2. Go to *About* and click **Open log folder**.

The folder opens in your file manager, with `lootingglass.log` in it.

If Settings won't open, go to the folder yourself:

- **Windows**: press **Win+R**, paste `%APPDATA%\lootingglass` and press Enter. The same path also
  works in File Explorer's address bar. The folder is inside `AppData`, which Explorer hides, so
  typing the path is quicker than clicking your way there.
- **Linux**: `~/.config/lootingglass`, or `$XDG_CONFIG_HOME/lootingglass` if you set that (in a
  file manager, press Ctrl+L and paste the path).

Next to it you may find `lootingglass.previous.log`: the log of the run before, or the first part
of this run if it has been going for a long time. If the problem happened before Looting Glass was
last restarted, or the current log doesn't mention it, attach that one too.

## 2. What to put in the report

- **What you did and what happened**: the keys you pressed, what you expected, and what you saw
  instead (nothing at all, an error message, the overlay in the wrong place, a wrong price…).
  Does it happen every time or only sometimes?
- **The version**: *Settings → About* shows it, such as "Version 0.13.0". Say how you installed
  it too (the Windows download, the Arch package, built from source…).
- **Your system**: Windows 10 or 11, or your Linux distribution and desktop (KDE Plasma, Hyprland,
  Sway…). On Linux, also copy the bottom line of *Settings → Shortcuts*, which starts with
  `Desktop:`.
- **Which game**: Path of Exile 1 or 2, and whether it runs in windowed fullscreen or
  fullscreen.
- **The item**, if the problem is about a price check: hover over it in the game, press
  **Ctrl+Alt+C**, and paste the text into the report.
- **The log**: drag `lootingglass.log` (and `lootingglass.previous.log` if it applies) into the
  report.
- **A screenshot**, if something looks wrong. Crop it to the overlay, so it doesn't show your chat.

## 3. Where to send it

[Open an issue on GitHub](https://github.com/looting-glass/desktop/issues/new). You'll need a
free GitHub account. Check the [open issues](https://github.com/looting-glass/desktop/issues)
first: if someone has already reported the same thing, add what you know there instead.

## What's in the log

The log is meant to be safe to attach to a public issue. It holds:

- The Looting Glass version, your operating system and, on Linux, how Looting Glass works with
  your desktop.
- Each shortcut you pressed, and how far the price check got: what kind of item it was (such as
  "Rare Boots"), whether the overlay opened and got the keyboard, where on the screen it was placed
  (on Windows, and on Linux desktops where the overlay is an ordinary window), and any error.
- Your league, how many listings a search found, and the lines of item text Looting Glass couldn't
  match to the trade site, with their numbers left out (`#% increased Bolt Speed`).
- Folders Looting Glass works with, with your home folder written as `~`, so your user name isn't
  in them.

Looting Glass doesn't write your account or character names, sellers' names, your chat, your
clipboard, or any password or login to it. Error messages go in as they are, though, and one can
quote what went wrong: a mistyped line of `config.toml`, say, or the start of data the overlay
couldn't read. The log is plain text, so open it in
Notepad or any text editor and read it before you attach it.

## More detail on Linux

Started from a terminal with debug output, Looting Glass also prints each trade search it sends,
with the item's mods, and the rate limits the trade site replies with:

```bash
RUST_LOG=lootingglass=debug lootingglass
```

That goes into `lootingglass.log` too, so the log of such a run holds more of your items than the
list above.

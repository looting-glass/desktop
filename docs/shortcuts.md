# Shortcuts

The global shortcuts work while you play, with the game in front. How to set them depends on the
desktop (below); the keys that work inside Looting Glass's own windows are
[at the end](#keys-inside-the-windows).

*Settings → Shortcuts* starts with *General*, where you choose the window a click on the tray icon
opens ([below](#tray-icon)). Under *Keyboard shortcuts* it lists the shortcuts in three sections:

| Action | Default | Id |
|---|---|---|
| **Price check** | | |
| Price check hovered item | Ctrl+D | `price-check` |
| Open hovered item on poedb or the wiki | unassigned | `item-info` |
| Hide price overlay | unassigned | `hide-overlay` |
| Switch between PoE 1 and PoE 2, for when the price check [can't tell](usage.md#price-check) | unassigned | `toggle-game` |
| Paste the [stash search](usage.md#stash-search) into the open search box | unassigned | `paste-stash-search` |
| **Windows** | | |
| Currency prices | Ctrl+Shift+D | `currency` |
| Manual price check | unassigned | `manual-check` |
| Looting Glass settings | unassigned | `settings` |
| **Chat commands** | | |
| Go to hideout (`/hideout`) | unassigned | `hideout` |
| Go to Kingsmarch (`/kingsmarch`, PoE 1) | unassigned | `kingsmarch` |
| Go to the menagerie (`/menagerie`, PoE 1) | unassigned | `menagerie` |
| Leave to character selection (`/exit`) | unassigned | `exit` |
| Your own commands | unassigned | `chat-1`, `chat-2`, … |

On KDE and Windows, the shortcuts that act on the game (price check, item info, paste stash search
and the chat commands, marked *In game* in Settings) work only while Path of Exile or one of
Looting Glass's own windows is in front. Elsewhere their keys stay the other programs': with *Go
to hideout* on F5, F5 still reloads a web page in your browser. The window shortcuts (currency
prices, manual check, Settings, switching game, hiding the overlay) work anywhere. Elsewhere,
every shortcut is global, so give the game ones keys nothing else uses.

On KDE, Sway and Umbriel, Looting Glass presses the game's Ctrl+C (and a chat command's Ctrl+A and
Ctrl+V) with **Right** Ctrl, so the Left Ctrl you may still be holding from Ctrl+D can't get in its
way. Keep Right Ctrl out of your own shortcuts there for the same reason.

## Tray icon

A click on the Looting Glass icon in the tray opens the currency window. To have it open another
window, choose it under *General → Clicking the tray icon opens* in *Settings → Shortcuts*:
Currency, Manual check or Settings. The icon's menu has all three either way. It's saved as
`[tray] click` in the [config file](configuration.md#tray-icon).

## Chat commands

A chat command shortcut sends one line to the game's chat, the way Awakened PoE Trade does: the
game takes no commands from other programs, so the line goes in as you would put it there. It
puts the line on the clipboard and presses Enter, Ctrl+A (so the line replaces anything left in
the chat box), Ctrl+V and Enter. Your clipboard text is put back right after; an image you had
copied isn't, and a clipboard manager such as Klipper keeps the line in its history. One key
press sends one line, nothing more.

Close the chat before pressing a chat command key. With the chat open, the first Enter sends what
you had typed there instead.

- It's sent only once Looting Glass has found the game window and given it the focus, so the keys
  never land in another window. Where the desktop doesn't let it do that (Focus *none* in
  [Desktops](desktops.md)), chat commands aren't available.
- A command only one game has, such as `/kingsmarch`, is sent only to that game, told apart by
  its window; otherwise a notification says why nothing was sent.
- It starts a quarter of a second after the key press, so the shortcut's own keys are let go
  first: Enter with Ctrl still held means something else to the game. Single keys such as F5
  work best.
- Chat commands are new: on Windows, Hyprland, Sway and Umbriel (experimental) they haven't been
  tried with the game yet.

Add your own under *Chat commands* with *Add your own command*, such as `/afk back in 5` or
`/dnd`, and press Save; then set its keys. Each gets an id (`chat-1`, `chat-2`, …) for the
desktop or `lootingglass trigger`, and a deleted command's id isn't given to a new one, so a key
still bound to it does nothing rather than send another command.

On Linux the shortcuts belong to the desktop, which registers them for Looting Glass through the
GlobalShortcuts portal. Desktops without that portal bind a key to the command
`lootingglass trigger <id>` instead, which hands the action to the running Looting Glass. How you
change them depends on the desktop. The id is the name the desktop knows the action by.

*Settings → Shortcuts* explains how to bind them on your desktop. Its bottom line says how
Looting Glass does each job there, such as
`Desktop: KDE · Shortcuts: KDE shortcuts · Copy: remote desktop portal · Focus: KWin script`,
which is worth including in a bug report. If the desktop can't do something the hotkey price
check needs, such as sending keys to the game, a note at the top says so.

## KDE Plasma

Change them right in *Settings → Shortcuts*: click a shortcut, press the keys you want (Esc
cancels, Backspace clears) and Save. A key another app already uses is shown with that app's
name, and Save moves it over.

These are the same shortcuts as in *System Settings → Shortcuts → Looting Glass*, so you can
change them in either place.

<img src="screenshots/settings-shortcuts.png" alt="Settings: shortcuts recorded right in the window on KDE" width="420">

## Hyprland (experimental)

> Hyprland support is experimental: it was written against Hyprland's documented `hyprctl`
> dispatchers and portal, but nobody has run it on Hyprland yet. Bug reports and fixes are very
> welcome.

Hyprland doesn't let apps choose their own keys: its config binds them. Looting Glass can write
those binds for you, so you set the keys in *Settings → Shortcuts* as on KDE, or you can write
them yourself.

### Set them in Settings

The first time, *Settings → Shortcuts* asks where Looting Glass may put a file of its own, next to
your config: `~/.config/hypr/lootingglass.lua` when you have `hyprland.lua`,
`~/.config/hypr/lootingglass.conf` otherwise. Change the place if you like, and click *Set up*.
Looting Glass writes the file and shows the line that loads it, with a *Copy* button. Add that
line to your own config yourself; Looting Glass never reads or changes it:

```lua
require("lootingglass")          -- hyprland.lua (Hyprland 0.55 and later)
```

```ini
source = /home/you/.config/hypr/lootingglass.conf     # hyprland.conf (up to Hyprland 0.56)
```

Then click a shortcut, press the keys you want (Esc cancels, Backspace clears) and Save. When the
keys changed, Looting Glass writes the whole file again and runs `hyprctl reload`, which reloads
all of Hyprland's config: anything you set for the session with `hyprctl keyword` goes back to
what your config says. Each of its binds has a description (`Looting Glass: price-check`), by
which it checks with `hyprctl binds -j` that Hyprland has loaded them; it shows the line again
while it hasn't.
The keys are kept in Looting Glass's config (`[hyprland]` in [Configuration](configuration.md)),
so a deleted file is written again; changes made in the file by hand are overwritten.

If your own config also binds one of Looting Glass's shortcuts, such as a `price-check` bind from
before, Settings names it: remove that bind, or the key may do the action twice. A key Hyprland
already binds to something else doesn't reach the Settings window, so it can't be recorded there.

To go back to binding the keys yourself, quit Looting Glass and remove `[hyprland]` from its
config (see [Configuration](configuration.md)); while that's there, it writes a deleted file
again. Then remove the line from your Hyprland config, delete the file and bind the keys as
below.

### Write them yourself

Skip *Set up* and bind the keys in your config, using the ids from the table above. *Settings →
Shortcuts* shows the lines for the config your Hyprland runs. In `hyprland.lua`:

```lua
hl.bind("CTRL + D", hl.dsp.global("dev.lootingglass.LootingGlass:price-check"))
hl.bind("F7", hl.dsp.global("dev.lootingglass.LootingGlass:toggle-game"))     -- optional
```

In `hyprland.conf`:

```ini
bind = CTRL, D, global, dev.lootingglass.LootingGlass:price-check
bind = , F7, global, dev.lootingglass.LootingGlass:toggle-game     # optional
```

Looting Glass asks Hyprland which of the two it runs when it starts, so after switching with
`hyprctl reload full-reset`, restart Looting Glass too.

If a bind does nothing, run `hyprctl globalshortcuts` to see the exact names your portal
registered.

## Sway (experimental)

> Sway support is experimental: nobody has run it with the game yet. Bug reports and fixes are
> very welcome.

Sway has no GlobalShortcuts portal, so bind keys to `lootingglass trigger <id>` in
`~/.config/sway/config`, using the ids from the table above, then reload Sway:

```
bindsym Ctrl+d exec lootingglass trigger price-check
bindsym F7 exec lootingglass trigger toggle-game     # optional
```

*Settings → Shortcuts* lists the command for every action. If Sway can't find `lootingglass`,
use the full path, such as `~/.local/bin/lootingglass` after `install.sh`.

## Umbriel (experimental)

> Umbriel support is experimental: nobody has run it with the game yet. Bug reports and fixes are
> very welcome.

Bind keys to `lootingglass trigger <id>` in the `[keybinds]` table of Umbriel's config, using the
ids from the table above:

```toml
[keybinds]
"Ctrl+D" = "spawn lootingglass trigger price-check"
"F7" = "spawn lootingglass trigger toggle-game"     # optional
```

*Settings → Shortcuts* lists the command for every action.

If *Settings → Shortcuts* says `Shortcuts: portal` instead of `Shortcuts: command` at the bottom,
your Umbriel registers the shortcuts for Looting Glass itself, and `lootingglass trigger` isn't
listening. Set the keys in its `[global_shortcuts]` section instead:

```toml
[global_shortcuts."dev.lootingglass.LootingGlass"]
"price-check" = "Ctrl+D"
"toggle-game" = "F7"     # optional
```

## Windows (experimental)

Looting Glass registers the shortcuts itself. Change them in *Settings → Shortcuts* as on KDE:
click a shortcut, press the keys you want (Esc cancels, Backspace clears) and Save. A key another
Looting Glass shortcut already has is shown with that shortcut's name, and Save moves it over.
Windows doesn't say which keys other apps have taken, so if a shortcut does nothing, give it keys
nothing else uses. They're stored in the [`[shortcuts]` section](configuration.md#shortcuts-windows)
of `config.toml`.

## Other desktops

Any other window manager without the GlobalShortcuts portal works the same way as Sway: bind a
key to run `lootingglass trigger <id>`. GNOME isn't supported;
[Desktops](desktops.md#why-gnome-isnt-supported) says why.

## Keys inside the windows

These work while a Looting Glass window has the focus, and can't be changed.

| Where | Key | What it does |
|---|---|---|
| Overlay | Esc or Space | Closes it (only Esc while it's pinned) |
| Overlay, with its handle (⠿) focused | Arrow keys | Moves it 10 pixels, 50 with Shift |
| Manual check | Ctrl+Enter | Price checks the pasted text |
| Currency window, in *You have* or *You want* | Down, Up | Opens the list, moves through it |
| | Enter | Picks the highlighted item |
| | Esc | Closes the list and keeps the item picked before |
| *Settings → Shortcuts*, while recording a key (KDE) | Esc | Cancels |
| | Backspace or Delete | Clears the shortcut |

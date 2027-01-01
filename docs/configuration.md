# Configuration

Choose *Settings…* in the tray icon's menu to change how Looting Glass searches and how it looks.
The overlay is placed by moving it (see [Price check](usage.md#price-check)). The settings are
stored as TOML in `~/.config/lootingglass/config.toml` (`%APPDATA%\lootingglass\config.toml` on
Windows), which you can also edit by hand while Looting Glass isn't running. *Settings → About*
shows the file's path.

<p>
  <img src="screenshots/settings-game.png" alt="Settings: game and league per game" width="420">
  <img src="screenshots/settings-trade.png" alt="Settings: trade options" width="420">
</p>

Every key is optional: a missing key keeps its default, shown below.

## Game

```toml
game = "poe1"            # the current game, "poe1" or "poe2"; a price check that sees the game window switches it
contact = ""             # optional contact info, appended to the User-Agent sent to the trade API

[poe1]
league = "Standard"

[poe2]
league = "Standard"
```

GGG asks trade API clients to identify themselves; `contact` lets you add an email address or
forum name to the requests Looting Glass sends.

## Trade

```toml
[trade]
status = "securable"     # "securable" (instant buyout), "available" (instant buyout and in person) or "any"
stat_tolerance = 20      # % below and above your roll used as the filter min and max (see min_only); the overlay's Widen doubles it
min_from_tier = false    # with Ctrl+Alt+C item text: min = bottom of the mod's tier range (the max is as min_only says)
min_only = false         # true = stat filters get no max; listings can then roll far better than your item
auto_search = true       # false = a price check shows the filters and searches when you press Search
max_results = 20         # listings shown
```

`status` is the trade site's listing status, the same in both games. Instant buyout, the default,
searches the listings you can buy from the seller's shop whether they're there or not, which is
how nearly everyone trades now. *Instant buyout and in person* adds sellers who are online to
trade face to face. A status Looting Glass doesn't know, and the `"online"` older versions saved,
read as instant buyout.

## Overlay

```toml
[overlay]
screen = ""              # monitor it was moved to, like "DP-1"; "" = the game's
side = "right"           # "left" or "right" of the screen
margin_top = 80          # pixels from the screen's top edge
margin_side = 24         # pixels from the screen's left or right edge
width = 380
max_height = 0           # 0 = fit the content, up to the screen height
pinned = false           # true = stay open when you click the game (close with ✕ or Esc)
```

Moving the overlay (dragging its handle, or the arrow keys on it) and resizing it update these.
The margins count from the screen's edges, over any panels. `side` is set only here: it's the
edge the overlay keeps its distance from, and resizing moves the opposite edge. The overlay shows
wider than `width` when its buttons need more room, as they do in a large or wide desktop font.

## Appearance

*Settings → Appearance* picks the colours and the text size of the overlay and the other windows,
with a preview of the overlay in the colours chosen.

<p>
  <img src="screenshots/settings-appearance.png" alt="Settings: theme tiles, theme code, text size and a preview of the overlay" width="420">
</p>

- **System** keeps your desktop's colours: the KDE colour scheme, or Windows' light or dark mode
  and accent colour (experimental).
- **Looting Glass, Exile, Frost and Verdant** are built-in themes, each with a light and a dark
  variant. *Auto* follows the system's light or dark mode.
- **Custom** uses your own background, accent and selection bar colours. Text, fields and borders
  are worked out from them so they stay readable.

Every theme but System has a theme code such as `lg1:1a1a24,8859a4,8859a4`. Copy it to share the
theme, or paste someone's code into the field to use theirs. Red, yellow and green keep their
meaning in every theme: deadly mods and falling prices are always red.

<p>
  <img src="screenshots/settings-custom-theme.png" alt="Settings: a custom theme in orange and teal, with its colour fields and theme code" width="420">
</p>

Switching between System and the other themes takes effect after Looting Glass restarts (*Save and
restart*); the others apply when you save.

**Text size** makes the text in every window smaller or larger than your desktop's font: *S*, *M*
(your desktop's font, the default), *L* or *XL*. Columns and windows grow with it, and it applies
when you save. On Windows, whose font is a little smaller than the size the windows were drawn
for, *L* matches it.

```toml
[appearance]
theme = "system"         # "system", "looting-glass", "exile", "frost", "verdant" or "custom"
mode = "system"          # a built-in theme's variant: "system" (Auto), "light" or "dark"
colors = ""              # "custom" only: a theme code (background, accent, selection bar)
text_size = "medium"     # "small", "medium" (the desktop's font), "large" or "extra-large"
```

On Windows the defaults are `theme = "looting-glass"` and `mode = "dark"`, the look of the
screenshots.

## Map check

```toml
[map_check]              # PoE 1 maps and PoE 2 waystones
enabled = true

[poe1.map_check]         # each game's marked mods, as mod text with numbers as #
deadly = ["Monsters reflect #% of Elemental Damage"]
annoying = []

[poe2.map_check]
deadly = []
annoying = []
```

Marks kept in `[map_check]` by Looting Glass 0.9 to 0.11 move to `[poe1.map_check]` on the first
start.

## Item info

```toml
[links]
site = "poedb"           # "poedb" (poedb.tw / poe2db.tw) or "wiki" (poewiki.net / poe2wiki.net)
```

## Updates

```toml
[updates]
check = true             # look for a new release at start-up and once a day
```

See [Updates](updates.md).

## Tray icon

```toml
[tray]
click = "currency"       # the window a click on the icon opens: "currency", "manual-check" or "settings"
```

Settings → Shortcuts sets it: see [Shortcuts](shortcuts.md#tray-icon).

## Shortcuts (Windows)

```toml
[shortcuts]              # Windows only; on Linux, shortcuts belong to the desktop (Hyprland: below)
price-check = "Ctrl+D"   # by shortcut id; one not listed keeps its default
toggle-game = ""
hideout = "F5"
chat-1 = "Ctrl+F6"
```

An empty value leaves the action unassigned. The ids are in [Shortcuts](shortcuts.md); keys
written as `price_check` by Looting Glass 0.11 and older still work.

## Shortcuts (Hyprland)

```toml
[hyprland]               # Hyprland only, once its shortcut file is set up in Settings
file = "/home/you/.config/hypr/lootingglass.lua"   # the file Looting Glass writes its binds to

[hyprland.keys]          # by shortcut id, like [shortcuts] on Windows
price-check = "Ctrl+D"
hideout = "F5"
```

Settings → Shortcuts writes both: see [Shortcuts](shortcuts.md#hyprland-experimental). An empty
value leaves the action unassigned; one not listed keeps its default.

## Chat commands

```toml
[chat]
last_id = 1              # the last id handed out, so a deleted command's isn't reused

[[chat.commands]]        # your own chat command shortcuts
id = "chat-1"
line = "/afk back in 5"
```

The built-in commands (hideout, Kingsmarch, the menagerie, character selection) need no entry
here. See [Shortcuts](shortcuts.md#chat-commands).

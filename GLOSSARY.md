# Looting Glass

A price checker that sits beside Path of Exile 1 and 2: the player copies an item in the game, and
Looting Glass searches the trade site and shows what it sells for. These are the words the code,
the docs and the issues use for it.

## Price checking

**Game**:
Path of Exile 1 or Path of Exile 2, written PoE 1 and PoE 2. Item text, stats and the trade site
differ between them.
_Avoid_: version, edition

**League**:
The trade league a game's searches look in, such as Standard or the current challenge league.

**Item text**:
What the game copies for the hovered item: Ctrl+C for the short form, Ctrl+Alt+C for the advanced
form with mod tiers and roll ranges.
_Avoid_: clipboard text, tooltip

**Price check**:
One look-up of one copied item, from its item text to the prices shown: its search, its listings
and whatever else prices it.
_Avoid_: lookup, query

**Manual check**:
A price check of item text the player pastes into the Manual price check window, without the game.

**Overlay**:
The window that shows a price check beside the game.
_Avoid_: popup, tooltip

**Pinned overlay**:
An overlay the player keeps open until they close it, instead of hiding when the game takes focus
back.

**Spec**:
Everything a search asks for: the game and league, the item type or the item class, the filters
and the options (listing status, corrupted and identified state, rarity).
_Avoid_: query (that is the trade API's request body), search params

**Item type**:
The type a search names, as the game names it: a base type such as "Vaal Regalia", or a gem.
Some the trade site lists under another type with a discriminator: the transfigured gem
"Bladefall of Trarthus" is "Bladefall" told apart by "alt_z".
_Avoid_: base (when a gem or a discriminator is meant)

**Filter**:
One criterion of a spec, which the player turns on or off: a property, a pseudo stat or a mod.
Its comparison says what the player can bound: a min and a max for a mod's roll, a min only for
a property such as armour, and neither for a yes/no filter such as an influence.
_Avoid_: stat row, condition

**Mod filter**:
A filter on one mod's trade stat, as opposed to a property or a pseudo stat, which adds up several
mods. A listed mod matches a mod filter that searches its stat, and the item pane marks it.

**Your roll**:
The value your own item's mod rolled, which its mod filter searches around; the item pane shows it
beside a listed mod that matches the filter ("yours 52").

**Widen**:
The overlay's edit that spreads every roll's and measured property's bounds at twice the
player's stat tolerance, for when a search finds too few listings; bounds the player typed stay.
_Avoid_: broaden

**Search**:
One request to the trade site for a spec, and the listings it returns.

**Refined search**:
A search again on the same item after the player edited its filters in the overlay.
_Avoid_: re-search, retry

**Listing**:
One item for sale that a search found: its price, item level, how long ago it was listed, and its
seller.
_Avoid_: result, offer

**Listed item**:
The item a listing sells, as the trade site's reply describes it: its name, properties, sockets and
mods with their affix ranks. Kept with the listing, so it can be shown without another request.

**Item pane**:
The pane that opens beside the overlay's listings when the player clicks one, showing its listed
item.
_Avoid_: details window, popup

**Affix rank**:
How good an affix rolled among that mod's ranks, as the trade site writes it: P for a prefix, S for
a suffix, and a rank where 1 is the best ("P6", "S1"). Each rank rolls in its own range. Not the
game's tier in advanced item text ("Tier: 4"), which is numbered differently.
_Avoid_: tier, grade, level

**Linked sockets**:
PoE 1's sockets, each with a colour, in groups whose gems support each other; a "6-link" has all
six in one group.

**Augment socket**:
A PoE 2 socket, without colour or links, that holds a rune, soul core or talisman, or is empty.
_Avoid_: rune socket (it holds more than runes)

**Exceptional item**:
PoE 2 gear with over 20% quality or more augment sockets than its base can have, which the game
names "Exceptional Sekheman Crest Shield". It's searched as its base, plus what makes it
exceptional.

**Stale listing**:
A listing older than a week, from a search that takes sellers who trade in person: shown dimmed,
and left out of the suggested price, since it most likely won't sell. An instant-buyout search
has none, since its listings can be bought with their sellers away.

**Suggested price**:
The price to list the item at, the middle of the cheapest listings that aren't stale.
_Avoid_: estimate, valuation

**Bulk exchange**:
The trade site's exchange for stackable items, and the cheapest offers it shows for one.

**poe.ninja price**:
An item's going rate from poe.ninja, shown for currency and other items it tracks.

## Currency

**Currency window**:
The window that converts an amount of one currency into another.

**Conversion**:
Turning an amount of one currency into another at the Currency Exchange's latest hourly rates.

**Route**:
The steps a conversion goes through, such as exalted to chaos to divine, when that gets more than
trading directly.

**Traded item**:
An item the Currency Exchange traded in its latest hour, which the currency window offers to pick.
_Avoid_: listed item (that is a listing's item)

**Pinned trade**:
A conversion the player keeps in the currency window to see its rate at a glance.
_Avoid_: favourite, pin (on its own, it means the pinned overlay)

## Maps

**Map check**:
The part of a price check for a map or waystone that lists its mods and marks the ones the player
finds deadly or annoying.

**Map bonus**:
What a map or waystone adds to the area it opens, as a percentage: item quantity, item rarity,
pack size and the like. The search's map filters cover each of them.

**Blight**:
Whether a PoE 1 map is a Blighted Map or a Blight-ravaged Map, as its name says. Each is priced
apart from a plain map of its tier.

**Mark**:
The player's verdict on a map mod, deadly or annoying, kept for every later map with that mod.

**Stash search**:
A search string for the game's stash search box that finds the player's maps with deadly mods.

## Shortcuts

**Shortcut**:
A global key that asks Looting Glass to do one thing: a price check, opening a window, a chat
command. Some work only while the game is in front.
_Avoid_: hotkey, keybind

**Chat command**:
A shortcut that sends one chat line to the game, such as `/hideout`: built in, or one of the
player's own.
_Avoid_: macro

## Looks

**Theme**:
The colours of every window: the desktop's own (System), a built-in one, or the player's own.

**Theme code**:
A theme written as one line, such as `lg1:1f1a17,e8833a,3fb5a8`, for sharing.

**Text size**:
How large the text is in every window: S, M, L or XL, where M is the desktop's own font.

## Platform

**Tray icon**:
Looting Glass's icon in the desktop's tray (on Windows, by the clock). Its menu opens every window;
a click on it opens the one the player chose, the tray click: the currency window unless they
chose the manual check or Settings.
_Avoid_: menu bar icon, status icon

**Desktop**:
The environment the app runs in: KDE Plasma, Hyprland, Sway, Umbriel or Windows. What the app can
do there (overlay, shortcuts, copying) depends on it.
_Avoid_: OS, window manager

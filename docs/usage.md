# Usage

## Price check

1. In the game, hover an item and press **Ctrl+D**.
2. The first time on KDE, Plasma asks you to confirm the shortcuts and to allow Looting Glass to
   control the keyboard. That permission lets Looting Glass press Ctrl+C in the game to copy the
   item. Both are remembered.
3. The overlay shows the item's price. Adjust the filters if you like, and press **Search** to
   see the listings for them.
4. Close the overlay with **Esc** or **Space**, or by clicking back into the game.

The overlay sits on top of the game, on the game's screen. Drag the ⠿ handle to move it and its
free edges to resize it; double-click the bottom edge to fit it to its content again. Let go over
another monitor to move it there: it then opens on that monitor from then on. To move it with the
keyboard, click the handle or Tab to it, then use the arrow keys: 10 pixels a press, 50 with Shift.
To keep it open while you play, click the pin next to ✕: it then stays until you press ✕ or Esc,
and remembers that setting. The button before the pin opens Settings.

Path of Exile 1 and 2 are both supported, each with its own league. A price check works out which
game it's for by itself, from the game window: its Steam app id, or its title ("Path of Exile" or
"Path of Exile 2"). Where Looting Glass can't see the game window (the manual check, or a desktop
whose Focus is *none* in [Desktops](desktops.md)), an item only one game has decides: maps,
divination cards, blueprints and contracts are PoE 1's, waystones and charms PoE 2's. Otherwise
it's the game you picked last. Either way the game it found becomes the current one, which the
overlay's first chip shows with its league.

Pick the game yourself from the tray menu, in *Settings → Game*, or with the
*Switch between PoE 1 and PoE 2* [shortcut](shortcuts.md), for the times it can't tell.

## What gets searched

**Uniques** are searched by name. **Rares and magic items** are searched by their mods: every
matched mod gets a row with min/max values, pre-filled with your roll give or take a tolerance
you can set (20% by default). *Leave the max empty* in *Settings → Trade* searches the min only,
but the listings can then roll far from your item, so their prices say little about it. (For a
"reduced" or "less" mod searched as a minus, the open end is the weaker one.) To look a little
further, press Widen or type a max on the rows where it matters instead.
Properties (armour, item level, sockets, quality, …) are searched for at least your item's value,
so they have a min only; a map's tier, searched exactly, has both. Yes/no filters, such as an
influence, have neither.

Each filter takes one line. A name too long for it ends in "…"; hover the row to read it whole.
Click a row to include it in the search or leave it out; included rows are tinted, with a bar on
the left. Typing a min or max includes the row too; empty the field to drop that bound, and type
decimals with a point or a comma (`1.5` or `1,5`). Sensible mods (life, resistances, movement
speed, …) are included by default. The layout follows Awakened PoE Trade and Exiled Exchange 2.

The price check searches once with these defaults. Changing filters doesn't search again by
itself: set everything you want, then press **Search**, which lights up while the listings are
for older filters. That keeps a round of edits to one request. To pick the filters before the
first search too, turn off *Search the trade site automatically* in *Settings → Trade*: a price
check then shows the filters, with Search lit, and searches only when you press it. The
poe.ninja and bulk exchange prices of currency, cards and gems still show right away.

When a search finds too few listings, click **Widen** beside Search: every mod and total is spread
at twice your tolerance (40% either side of your roll by default), and armour, damage and the other
measured properties search that far below your item's value. Counts and levels (item level, gem
level, quality, sockets, links, a map's tier) stay as they are, and so does any min or max you
typed. With *Use the bottom of the mod's tier* on, a mod's min goes to whichever is lower, the
bottom of its tier or the wider range. Like any edit it waits for Search; click Widen again to go
back.

- **Totals.** Resistances, life, mana, energy shield and attributes are also searched as the
  trade site's pseudo totals (for example total elemental resistance), so items with the same
  value split differently still match. The single mods stay listed for an exact search. Filters
  are grouped into foldable Properties, Totals and Mods sections.
- **Base type, corruption and rarity.** Rares search their whole item class (any boots, say);
  click *Any Boots* to search only their exact base (hover it to see which). Click *Corrupted*
  to go from any, to not corrupted, to corrupted only. Uniques and gems start at their own state.
  Unidentified listings are left out, since their rolls are still a gamble, and an unidentified
  item searches unidentified ones only. Click *Identified* to go round identified only, either,
  and unidentified only. Currency, gems and divination cards are never unidentified and don't
  show it.
  Items search their own rarity: click *Rarity* to pick another, any non-unique, or any rarity.
  Click *Sellers* to switch between the listings your settings search (instant buyout by default)
  and any seller's, for when too few listings show.
- **Mod tiers and kinds.** Copy the item with advanced item text (**Ctrl+Alt+C** in the game)
  and the end of each mod's line shows its tier, such as "T2", with top tiers highlighted; hover
  the row for the possible roll range ("50–59"). A mod with no tier that isn't an ordinary
  explicit one shows its kind there instead: *Implicit*, *Rune*, *Fractured*, *Crafted*,
  *Enchant*, *Desecrated*, *Skill* (a PoE 2 weapon's "Grants Skill: Level 17 …") or *Sanctum* (a
  relic's mods). Optionally, the filter minimum is the bottom of the roll's tier instead of the
  tolerance (see [Configuration](configuration.md#trade)). A "less" or "reduced" mod that the
  trade site lists only as "more" or "increased" is searched as that stat, with its numbers
  negative: 25% less is -25% more.
- **Sockets and influences.** PoE 1 links and sockets (5- and 6-links are searched by default),
  Shaper, Elder and Conqueror influences, fractured, synthesised, Searing Exarch, Eater of Worlds
  and veiled items. PoE 2 rune sockets, with the socketed runes as their own mods.
- **Cluster jewels** by passive count, enchant (a large one's type, such as Trap and Mine Damage,
  included) and notables. **Gems** by their level and quality; a PoE 1 transfigured gem, such as
  Bladefall of Trarthus, as that gem and not the one it's made from.
- **Defences and weapons.** Armour, evasion, energy shield and physical DPS are compared at 20%
  quality, the way the trade site does. Weapons get physical, elemental and total DPS, attack
  speed and critical chance filters. PoE 2 items with Spirit get a *Spirit* filter.
- **Quality.** Gear, flasks and gems that show their quality get a *Quality* filter. It starts on
  for a gem, and for anything else only past 20%, which no currency adds: up to 20%, a listing with
  less quality may be the same item a few currencies later.
- **Exceptional items (PoE 2)** have over 20% quality or extra sockets. One with no more than
  20% quality has the sockets, so its *Rune Sockets* filter starts on if it's a normal item, whose
  price they set, and off if it's magic or rare, which sells for its mods.
- **Maps and waystones.** Maps (PoE 1) and waystones (PoE 2) are searched by their tier within
  their category, with their mods as optional filters. Their bonuses are filters too, at least as
  high as their own: a map's Item Rarity and, on older maps, Item Quantity start on, Monster Pack
  Size and Atlas Drops off; a waystone's Item Rarity and Pack Size start on, Monster Rarity,
  Monster Effectiveness and Waystone Drop Chance off. Blighted and Blight-ravaged maps search only
  maps blighted the same way.

**Currency and other stackables** (fragments, essences, scarabs, divination cards, runes, omens,
…) show their poe.ninja price with the 7-day trend and the value of the whole stack. Next to it
are the cheapest offers on the trade site's bulk exchange right now, with stock, the price per
unit and a link to the same exchange search.

<p>
  <img src="screenshots/poe1-currency.png" alt="PoE 1 currency price check with poe.ninja value" width="300">
  <img src="screenshots/poe2-currency.png" alt="PoE 2 currency price check with poe.ninja value" width="300">
</p>

Listings show price, item level, listing age and seller. *Trade* opens the full search on
the game's trade site (pathofexile.com for PoE 1, pathofexile2.com for PoE 2).

### A listing's item

Click a listing, or move to it with Tab and press Enter or Space, to see the item it sells in a pane
beside the listings: its picture, name and base, rarity, item level and requirements, its
properties, its sockets, and its mods under a heading for each kind (implicit, rune, fractured,
explicit, crafted, …). Each prefix and suffix shows its rank as the trade site writes it, P for a
prefix and S for a suffix, 1 the best (P6 is a prefix of rank 6; rank 1 stands out in the accent
colour), and the range that rank rolls in. Values the item's own mods raise are in the accent
colour, as the game shows them in blue. Corrupted, mirrored, unidentified and influences show under
the name.

A mod that one of your enabled filters searches for has the filter rows' accent bar, with your own
roll beside it ("yours 52"), and the top of the pane says how many of your enabled mod filters the
item matches ("Matches 2 of your 3 mod filters"). Turning a filter on or off updates the marks.
Totals such as "+52 total maximum Life" add up several mods, so they mark none.

Sockets show as each game has them. In PoE 1, they're drawn as the game draws them on the item, in
their colours and joined by a bar where linked (hover one for its colour's name), with the count and
the longest link beside the heading ("4 sockets · 4-link"). In PoE 2, each augment socket shows the
rune, soul core or talisman in it, or *Empty*, with how many are filled ("1 of 2 filled").

The pane slides out on the right of the listings, and near the edge of the screen the overlay slides
left with it, only as far as the pane needs. The overlay folds its filters away while the pane is
open. Click another listing to see its item instead. Clicking the open listing again, *Hide*, Esc or
a new price check closes the pane and unfolds the filters if they were open. The pane shows what the
search already fetched, so it sends no trade requests; only the item's picture comes from the game's
image server, as currency icons do.

<img src="screenshots/item-pane.png" alt="The overlay with a listing's item open in a pane beside it" width="600">

### Suggested price

Above the listings, beside the item's links (poedb or the wiki, and the trade site), Looting Glass
suggests what to list your item at, such as *List at about 4 exalted*. Currency,
divination cards and gems get none: they sell in stacks or by level, and poe.ninja and the bulk
exchange price them already.

The suggestion comes from the listings the price check already fetched, with no extra requests
to the trade site. Only the currency rates are fetched, from GGG's public Currency Exchange
history, at most once an hour:

- **Stale listings are left out, when sellers can be in person.** An instant-buyout listing can
  be bought whether its seller is there or not, so however old it is, it's still the price to
  beat, and it counts. A search for *Instant buyout and in person* or *Any* can't tell which
  listings are in person, so there a listing more than a week old is left out: it most likely
  won't sell, from an AFK seller or a price set as bait. It stays in the list, faint, and
  hovering it says why.
- **The middle of the five cheapest.** Of the listings that count, cheapest first, the suggestion
  is the median of the first five, so one undercutter or mistyped price can't set it, and it
  stays at the low end, where items sell.
- **In the most common currency.** It's in the currency most of those five ask in. The others
  are converted at the Currency Exchange's rates for the latest hour; one in a currency
  without a rate is left out.
- **Rounded** to two significant figures: 12.4 becomes 12, and 1,234 becomes 1,200.
- **Too few to say.** With fewer than three listings to compare, it says so instead of
  guessing, and says *too few recent listings* when stale listings were left out.

## Manual check

To check an item without the hotkey, for example one a friend sent you or one from a forum post,
choose *Manual check…* in the tray icon's menu. Paste the item text and press **Check price** or
Ctrl+Enter. The results open in the overlay as usual.

![Manual price check window with pasted item text](screenshots/manual-check.png)

## Currency

The currency window prices currency and other stackables you can't hover, and finds the best
way to trade one into another. Click the tray icon or press Ctrl+Shift+D (see
[Shortcuts](shortcuts.md)); a click on the icon can
[open another window](shortcuts.md#tray-icon) instead.

![Currency window: 300 exalted into divine, with a better route through an uncut support gem](screenshots/currency-window.png)

- **You have.** Type to search, or open the list and pick with the mouse or the arrow keys and
  Enter. The list holds what was traded on the in-game Currency Exchange in the last hour, each
  with its icon and poe.ninja price: the name you type first, then the most valuable. The one
  you pick shows its price and 7-day trend below it.
- **You want.** Pick a second item to see what your amount trades for. When going through one
  currency in between gets at least 2% more, that route is shown on top, highlighted with how
  much more it gets (exalted into divine through chaos can beat exalted into divine, for
  example), and the direct trade below it. A step only counts when your amount is a small
  share of what traded in that hour, and when its rate is close to the items' going price on
  poe.ninja, so a few odd trades in a thin market don't show a rate you couldn't get.
- **Pinned trades.** *Pin trade* keeps the pair in the sidebar, for the trades you check often:
  click one to fill both fields, or its × (or *Unpin*) to remove it. Pins are kept per game.
- **Check on the exchange.** The rates are the average of the trades on the in-game Currency
  Exchange in the last hour, which GGG publishes once an hour. To see what you can get right
  now, check the route on the trade site's bulk exchange: one trade request per step, with the
  cheapest offer and its stock, and a link to the search.

## Map check

For Path of Exile 1 maps and Path of Exile 2 waystones, the price check also lists the mods above
the listings, with the tier and bonuses (atlas drops, rarity, pack size). Mark the mods you care
about:

- Click a mod once to mark it **annoying** (yellow), again for **deadly** (red), and once more to
  clear it.
- Marks cover every roll of a mod, so the next map with a mod you can't run shows it in red right
  away.
- Each game keeps its own marks. *Settings → Maps* lists those of the game picked under
  *Settings → Game*, and takes pasted mod lines.

The map check is on by default; turn it off under *Settings → Game*. The price check works on maps
either way.

### Stash search

*Copy stash search*, next to the mods in the overlay and in *Settings → Maps*, makes a search that
highlights every map or waystone without any of your deadly mods. Everything it highlights is safe
to run, without checking maps one by one. To use it:

1. Mark at least one mod as deadly. Without one there's nothing to search for, and the button
   stays dimmed.
2. Click *Copy stash search*. The search is now on your clipboard.
3. In the game, open your stash (or a vendor's window), press Ctrl+F, then Ctrl+V to paste it.

Paste it before your next price check: a price check copies the item over it.

Or skip the copying: give *Paste stash search* keys in *Settings → Shortcuts* (it has none to
start with). With the stash's (or a vendor's) search box open (Ctrl+F), one press pastes the search
from your deadly marks straight into it, and your clipboard keeps what it held.

The search names each deadly mod by the shortest part of its text that's nowhere else on a safe
map: not in another mod, a base name or the lines every map shows. A part can still turn up in a
rare map's random name; that safe map then just isn't highlighted, and a deadly one never is.
Unidentified maps are never highlighted either: their mods are hidden until you identify them.

Both games take 250 characters at most. When your deadly mods don't all fit, when one has no words
of its own (its whole text is part of another mod's), or when a mark isn't a mod the game knows (a
typo in a pasted line), Looting Glass says which ones the search leaves out.

![Map check: a map's mods with deadly and annoying ones marked](screenshots/map-check.png)

## Item info

The *Open hovered item on poedb or the wiki* [shortcut](shortcuts.md) and the overlay's info
button open the item's page on poedb (poedb.tw or poe2db.tw), or on the community wiki if you
prefer (see [Configuration](configuration.md)). Uniques open by name, everything else by base
type.

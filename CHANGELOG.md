# Changelog

## [0.14.0](https://github.com/looting-glass/desktop/compare/v0.13.3...v0.14.0) (2027-01-01)

### Features

* **overlay:** option to search only when Search is pressed ([#299](https://github.com/looting-glass/desktop/pull/299))
* **trade:** option to leave stat filters' max empty ([#298](https://github.com/looting-glass/desktop/pull/298))

## [0.13.3](https://github.com/looting-glass/desktop/compare/v0.13.2...v0.13.3) (2026-12-23)

### Bug Fixes

* **trade:** search PoE 1 map bonuses, cluster jewel types, transfigured gems, relics and blighted maps ([#291](https://github.com/looting-glass/desktop/pull/291))
* **trade:** search PoE 2 Spirit, waystone bonuses, granted skills, relic and "less" mods ([#290](https://github.com/looting-glass/desktop/pull/290))
* **trade:** match stats with numbers of their own or a label after the text ([#289](https://github.com/looting-glass/desktop/pull/289))

## [0.13.2](https://github.com/looting-glass/desktop/compare/v0.13.1...v0.13.2) (2026-12-22)

### Upgrading

* Searches now leave unidentified listings out, unless the item you check is unidentified. Click *Identified* in the overlay until it says *any* to include them.

### Features

* **overlay:** search for identified or unidentified items, beside Corrupted ([#282](https://github.com/looting-glass/desktop/pull/282))

### Bug Fixes

* **kde:** lift the shortcut pause on quit instead of panicking ([#279](https://github.com/looting-glass/desktop/pull/279))
* **hyprland:** keep the cursor in place when the game already has the focus ([#280](https://github.com/looting-glass/desktop/pull/280))

## [0.13.1](https://github.com/looting-glass/desktop/compare/v0.13.0...v0.13.1) (2026-12-20)

### Removed

* The overlay's *Copy price note* button is gone, to leave the listings more room. The suggested price still shows beside the item's links.

### Upgrading

* A gem's quality, and an item's quality over 20%, are now searched from the start, so listings with less quality are left out. Untick *Quality* in the overlay to include them.

### Features

* **overlay:** widen every filter's range with one click ([#274](https://github.com/looting-glass/desktop/pull/274))
* **overlay:** tidy the filters so the listings keep room ([#273](https://github.com/looting-glass/desktop/pull/273))
* choose which window a click on the tray icon opens ([#270](https://github.com/looting-glass/desktop/pull/270))
* offer a quality filter, and search PoE 2 exceptional gear by its extra sockets ([#264](https://github.com/looting-glass/desktop/pull/264))
* say in the log where a price check stopped, and keep the user name out of it ([#260](https://github.com/looting-glass/desktop/pull/260))

### Bug Fixes

* **poe2:** search exceptional gear under its base ([#263](https://github.com/looting-glass/desktop/pull/263))
* **poe2:** match tablet mods to the trade site's stats ([#259](https://github.com/looting-glass/desktop/pull/259))

## [0.13.0](https://github.com/looting-glass/desktop/compare/v0.12.2...v0.13.0) (2026-12-15)

### Upgrading

* A price check now searches only items of your item's rarity, so a rare no longer matches uniques and magic items with the same stats. Pick another rarity, or any, from *Rarity* in the overlay's search options.

### Features

* **overlay:** mark the listed item's mods that match your filters ([#254](https://github.com/looting-glass/desktop/pull/254))
* **overlay:** open a listing's item in a pane beside the listings ([#253](https://github.com/looting-glass/desktop/pull/253))
* write the log to a file players can attach to a report ([#251](https://github.com/looting-glass/desktop/pull/251))
* **trade:** keep each listing's item from its fetch reply ([#252](https://github.com/looting-glass/desktop/pull/252))
* **appearance:** choose the text size, applied to every window at once ([#233](https://github.com/looting-glass/desktop/pull/233))
* **overlay:** pick the rarity to search, starting at the item's own ([#232](https://github.com/looting-glass/desktop/pull/232))

### Bug Fixes

* **windows:** record shortcuts by pressing them, as on KDE ([#250](https://github.com/looting-glass/desktop/pull/250))
* **poe2:** open the trade site on pathofexile2.com ([#245](https://github.com/looting-glass/desktop/pull/245))
* **dev:** leave the global shortcuts to the app in the tray ([#243](https://github.com/looting-glass/desktop/pull/243))
* **overlay:** a tool window where Qt has no Wayland compositor, so off-screen snapshots work ([#239](https://github.com/looting-glass/desktop/pull/239))
* **about:** release-note links in the theme's link colour ([#237](https://github.com/looting-glass/desktop/pull/237))
* load currency icons that poe.ninja gives as full URLs ([#241](https://github.com/looting-glass/desktop/pull/241))
* **kde:** lift the shortcut pause when recording ends or the app quits ([#235](https://github.com/looting-glass/desktop/pull/235))

## [0.12.2](https://github.com/looting-glass/desktop/compare/v0.12.1...v0.12.2) (2026-12-11)

### Bug Fixes

* **overlay:** keep the card wide enough for its buttons ([#219](https://github.com/looting-glass/desktop/pull/219))

### Performance

* build a smaller release binary ([#216](https://github.com/looting-glass/desktop/pull/216))
* load every image through a provider, so Qt doesn't load all image plugins ([#215](https://github.com/looting-glass/desktop/pull/215))

## [0.12.1](https://github.com/looting-glass/desktop/compare/v0.12.0...v0.12.1) (2026-12-08)

### Upgrading

* Price checks in both games now search instant buyout listings, which you can buy from the seller's shop whether they're there or not. Configs that searched online sellers (the old default) switch to instant buyout. To include sellers who trade in person, pick *Instant buyout and in person* in Settings → Trade.

### Features

* search the instant-buyout listings players trade with, in both games ([#197](https://github.com/looting-glass/desktop/pull/197))

### Bug Fixes

* old instant-buyout listings count toward the suggested price ([#207](https://github.com/looting-glass/desktop/pull/207))
* bundled icons for the overlay's grip and warning, and for buttons without one ([#181](https://github.com/looting-glass/desktop/pull/181))
* size the text and its columns from the desktop's font ([#180](https://github.com/looting-glass/desktop/pull/180))
* **overlay:** a drag doesn't throw while the overlay's monitor is unlisted ([#185](https://github.com/looting-glass/desktop/pull/185))
* **windows:** delete the tray menu on quitting, and keep its action typed ([#186](https://github.com/looting-glass/desktop/pull/186))
* **overlay:** keep the pin when the app restarts ([#189](https://github.com/looting-glass/desktop/pull/189))

## [0.12.0](https://github.com/looting-glass/desktop/compare/v0.11.1...v0.12.0) (2026-12-06)

* **windows:** `[shortcuts]` in `config.toml` now lists hotkeys by shortcut id (`price-check = "Ctrl+D"`), so chat commands can have keys too. Hotkeys saved by 0.11 (`price_check`) still read, but once Settings saves them, 0.11 and earlier no longer find them.

### Features

* game shortcuts work only while the game is in front (KDE, Windows) ([#151](https://github.com/looting-glass/desktop/pull/151))
* **overlay:** a Settings button next to the pin ([#138](https://github.com/looting-glass/desktop/pull/138))
* a shortcut that pastes the stash search into the game's search box ([#137](https://github.com/looting-glass/desktop/pull/137))
* **hyprland:** set shortcuts in Settings ([#121](https://github.com/looting-glass/desktop/pull/121))
* chat command shortcuts, and a Shortcuts page in sections ([#119](https://github.com/looting-glass/desktop/pull/119))
* map check for PoE 2 waystones, and a stash search from your marks ([#118](https://github.com/looting-glass/desktop/pull/118))
* **overlay:** suggest a price to list at, leaving out stale listings ([#117](https://github.com/looting-glass/desktop/pull/117))
* tell PoE 1 and PoE 2 apart from the game window ([#116](https://github.com/looting-glass/desktop/pull/116))

### Bug Fixes

* **trade:** PoE 2 searches ask for instant buyout when Settings do ([#178](https://github.com/looting-glass/desktop/pull/178))
* overlapping price checks show only the latest item's results ([#173](https://github.com/looting-glass/desktop/pull/173))
* **trade:** keep each base type once, however the trade data lists them ([#167](https://github.com/looting-glass/desktop/pull/167))
* cancel a check's market prices with it, and never hang or crash on a bad value ([#150](https://github.com/looting-glass/desktop/pull/150))
* **config:** keep a broken config aside, and save off the lock ([#149](https://github.com/looting-glass/desktop/pull/149))
* **overlay:** say how to use the stash search, and why there's none yet ([#134](https://github.com/looting-glass/desktop/pull/134))
* **overlay:** stay on screen while the game copies the item ([#133](https://github.com/looting-glass/desktop/pull/133))
* **overlay:** show a failed copy's error on its own, with no stale item ([#132](https://github.com/looting-glass/desktop/pull/132))
* **settings:** keep the line typed for your own chat command ([#131](https://github.com/looting-glass/desktop/pull/131))
* **settings:** read the Maps marks only once the config has loaded ([#127](https://github.com/looting-glass/desktop/pull/127))
* **linux:** press Right Ctrl for Ctrl+C, so the game always sees Ctrl ([#126](https://github.com/looting-glass/desktop/pull/126))
* **overlay:** keep the link and Search buttons steady between checks ([#115](https://github.com/looting-glass/desktop/pull/115))

## [0.11.1](https://github.com/looting-glass/desktop/compare/v0.11.0...v0.11.1) (2026-12-04)

* **overlay:** Changing filters no longer searches by itself: set them, then press *Search*. The *Online*/*Any* button is now the *Sellers* option next to *Corrupted*.

### Bug Fixes

* **overlay:** search only when Search is pressed ([#109](https://github.com/looting-glass/desktop/pull/109))
* **overlay:** empty a filter's min or max to drop that bound ([#107](https://github.com/looting-glass/desktop/pull/107))
* **overlay:** click a deselected filter row to turn it back on ([#102](https://github.com/looting-glass/desktop/pull/102))

## [0.11.0](https://github.com/looting-glass/desktop/compare/v0.10.0...v0.11.0) (2026-12-04)

### Upgrading

* **linux:** Looting Glass draws its windows on the CPU now, which saves memory while it waits in the tray and opens the overlay faster. If something draws wrongly, start it with `QT_QUICK_BACKEND=rhi` to use the GPU again, and please report it.
* **trade:** Stat filters now search a span around your roll, with a max as well as a min, and the default *Stat tolerance* is 20% either side. An existing `config.toml` keeps the old 10%, which can leave few listings: raise it in *Settings → Trade*, or set `stat_tolerance = 20`.
* **currency:** Clicking the tray icon now opens the new currency window. The manual check is still in the tray icon's menu.

### Features

* **currency:** price search window with exchange routes ([#90](https://github.com/looting-glass/desktop/pull/90))
* **overlay:** toggle filters by clicking their row ([#80](https://github.com/looting-glass/desktop/pull/80))

### Bug Fixes

* **hyprland:** copy and refocus with Hyprland's Lua config ([#89](https://github.com/looting-glass/desktop/pull/89))

### Performance

* lower memory and faster start-up ([#94](https://github.com/looting-glass/desktop/pull/94))

## [0.10.0](https://github.com/looting-glass/desktop/compare/v0.9.3...v0.10.0) (2026-11-28)

### Features

* **appearance:** themes with custom colours ([#70](https://github.com/looting-glass/desktop/issues/70)) ([8422a78](https://github.com/looting-glass/desktop/commit/8422a78eb196b6dcb9ae844f5a7de446da56d9c4)), closes [#55](https://github.com/looting-glass/desktop/issues/55)
* **linux:** Sway and Umbriel hotkeys, copying and refocusing ([#68](https://github.com/looting-glass/desktop/issues/68)) ([bb48b75](https://github.com/looting-glass/desktop/commit/bb48b75b005062d53f1bf49216343839c854190c))
* **settings:** show how Looting Glass works with this desktop ([#74](https://github.com/looting-glass/desktop/issues/74)) ([1161df8](https://github.com/looting-glass/desktop/commit/1161df81426bf279d394b27fcf465d2e0ddea2db))
* **windows:** update notifications as tray toasts ([#73](https://github.com/looting-glass/desktop/issues/73)) ([09c4b42](https://github.com/looting-glass/desktop/commit/09c4b426ef8d464be7492e401e644bc22b04ae4e))


### Bug Fixes

* **linux:** keep the trigger socket and compositor IPC running through errors ([#71](https://github.com/looting-glass/desktop/issues/71)) ([c800011](https://github.com/looting-glass/desktop/commit/c8000112f698159e85507d7461c3d2e13fad2f0b))
* **overlay:** follow the cursor while dragged, and move between monitors ([#77](https://github.com/looting-glass/desktop/issues/77)) ([baf7a4f](https://github.com/looting-glass/desktop/commit/baf7a4f0a9e37f5e229b400133c03fed130dddc7))
* **update:** only offer a release once its downloads are attached ([#60](https://github.com/looting-glass/desktop/issues/60)) ([22e3a41](https://github.com/looting-glass/desktop/commit/22e3a412c0f220babd28b7787c8995cc88e7cf75))

## [0.9.3](https://github.com/looting-glass/desktop/compare/v0.9.2...v0.9.3) (2026-11-24)

### Bug Fixes

* **trade:** wait for the trade API's rate limits instead of hitting them ([966a8cf](https://github.com/looting-glass/desktop/commit/966a8cf29c1c066e108c3d1c7e8a42669cd94ccc))

## [0.9.2](https://github.com/looting-glass/desktop/compare/v0.9.1...v0.9.2) (2026-11-22)

### Bug Fixes

* tell the user what the update check found and when an update is done ([#52](https://github.com/looting-glass/desktop/issues/52)) ([986ec5c](https://github.com/looting-glass/desktop/commit/986ec5c53c7796d5e8882d8516dc2b6a76f8522f))

## [0.9.1](https://github.com/looting-glass/desktop/compare/v0.9.0...v0.9.1) (2026-11-22)

### Features

* **linux:** edit global shortcuts in settings, synced with KDE ([#48](https://github.com/looting-glass/desktop/issues/48)) ([803c9c9](https://github.com/looting-glass/desktop/commit/803c9c91b20de56448c9d50980d37a0b97f8524e))
* map check inside the price check; maps priced by tier ([#51](https://github.com/looting-glass/desktop/issues/51)) ([8745440](https://github.com/looting-glass/desktop/commit/8745440ee82b9340682460f69f58d0731e74073b))


### Miscellaneous

* release 0.9.1 ([8c7e8bb](https://github.com/looting-glass/desktop/commit/8c7e8bb2d9d0a4de27f5c585bc7dd800f035df4b))

## [0.9.0](https://github.com/looting-glass/desktop/compare/v0.8.0...v0.9.0) (2026-11-21)

### Features

* map check is PoE 1 only, with an on/off option ([#45](https://github.com/looting-glass/desktop/issues/45)) ([8e2c601](https://github.com/looting-glass/desktop/commit/8e2c60180fddc7301d91bd005809f606e5526662))


### Bug Fixes

* tray icon in the new purple-pink colours ([#46](https://github.com/looting-glass/desktop/issues/46)) ([44abb72](https://github.com/looting-glass/desktop/commit/44abb7256ff041a32ceb3ae251a8b6f52040e954))

## [0.8.0](https://github.com/looting-glass/desktop/compare/v0.7.0...v0.8.0) (2026-11-21)

### Features

* bulk exchange offers for currency and other stackables ([#43](https://github.com/looting-glass/desktop/issues/43)) ([fdb040c](https://github.com/looting-glass/desktop/commit/fdb040ce0f99b390a7eef3f1ffe4ba91fc5490d8))
* map check that highlights dangerous map mods ([#44](https://github.com/looting-glass/desktop/issues/44)) ([6eb612e](https://github.com/looting-glass/desktop/commit/6eb612ea94531c5fc42f209759e91687c097a334)), closes [#26](https://github.com/looting-glass/desktop/issues/26)
* purple-pink app icon to match the app's accent ([#40](https://github.com/looting-glass/desktop/issues/40)) ([2e89bec](https://github.com/looting-glass/desktop/commit/2e89bec5a091509935e4ec125f80c6a6b358316a))
* show mod tiers and roll ranges from advanced item text ([#42](https://github.com/looting-glass/desktop/issues/42)) ([15ace41](https://github.com/looting-glass/desktop/commit/15ace41ffce1a45a168b86640757fcf9e423b31b)), closes [#27](https://github.com/looting-glass/desktop/issues/27)

## [0.7.0](https://github.com/looting-glass/desktop/compare/v0.6.0...v0.7.0) (2026-11-21)

### Features

* search on sockets, links, influences and special bases ([#36](https://github.com/looting-glass/desktop/issues/36)) ([7d552d4](https://github.com/looting-glass/desktop/commit/7d552d41ef32e8cbe88e76827473c56ac42ead5e)), closes [#25](https://github.com/looting-glass/desktop/issues/25)

## [0.6.0](https://github.com/looting-glass/desktop/compare/v0.5.0...v0.6.0) (2026-11-21)

### Features

* open the hovered item on the wiki or poedb ([#32](https://github.com/looting-glass/desktop/issues/32)) ([fc55126](https://github.com/looting-glass/desktop/commit/fc551265b0d40610da3ce1a5d352f36f19326473))
* search on pseudo stat totals (resistances, life, attributes) ([#31](https://github.com/looting-glass/desktop/issues/31)) ([c807438](https://github.com/looting-glass/desktop/commit/c80743896689b29745690f77293085887b693fc0))

## [0.5.0](https://github.com/rockymontana/looting-glass/compare/v0.4.1...v0.5.0) (2026-11-21)

### Features

* check for updates and install them ([#21](https://github.com/rockymontana/looting-glass/issues/21)) ([8d1cd98](https://github.com/rockymontana/looting-glass/commit/8d1cd9806ddcde7d6a0e3a92bb0ea94ab4a878c6))
* version footer and single-instance guard ([#19](https://github.com/rockymontana/looting-glass/issues/19)) ([96282ab](https://github.com/rockymontana/looting-glass/commit/96282abbf020462ccc47a4c90b2648da0b7a3d3d))

## [0.4.1](https://github.com/rockymontana/looting-glass/compare/v0.4.0...v0.4.1) (2026-11-20)

### Bug Fixes

* **windows:** match the KDE look in light and dark mode ([#16](https://github.com/rockymontana/looting-glass/issues/16)) ([25fb0be](https://github.com/rockymontana/looting-glass/commit/25fb0be09803a3b42b45b60683852be790fb9bf3))

## [0.4.0](https://github.com/rockymontana/looting-glass/compare/v0.3.0...v0.4.0) (2026-11-20)

### Features

* rename the app to Looting Glass ([#11](https://github.com/rockymontana/looting-glass/issues/11)) ([372970c](https://github.com/rockymontana/looting-glass/commit/372970ca183b74ae44885b9435d689b9371903f4))

## [0.3.0](https://github.com/rockymontana/loot-lens/compare/v0.2.0...v0.3.0) (2026-11-20)

### Features

* **overlay:** pin button to keep the overlay open ([#6](https://github.com/rockymontana/loot-lens/issues/6)) ([58ed2f3](https://github.com/rockymontana/loot-lens/commit/58ed2f3cb8ff104b1d30b674d372e01c0e094c8a))


### Bug Fixes

* **windows:** follow the system light/dark theme in the overlay ([#4](https://github.com/rockymontana/loot-lens/issues/4)) ([34f33d6](https://github.com/rockymontana/loot-lens/commit/34f33d63a2b898e52704fbed191feb11438b4c68))

## [0.2.0](https://github.com/rockymontana/loot-lens/compare/v0.1.0...v0.2.0) (2026-11-20)

### Features

* **windows:** experimental Windows build with installer ([#2](https://github.com/rockymontana/loot-lens/issues/2)) ([8cbc995](https://github.com/rockymontana/loot-lens/commit/8cbc995069005075a9a475a4503b9863c1010d00))

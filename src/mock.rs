//! Dev aid: `LOOTINGGLASS_MOCK=1` answers every trade API and poe.ninja request with canned data,
//! without touching the network, so UI work can run as often as needed without rate limits.
//! The stats and bases cover the items in `dev/*.txt`; other mods show up as unmatched.

use crate::config::Game;
use serde_json::{Value, json};
use std::sync::LazyLock;

/// Always on in unit tests, so tests never touch the network.
pub fn enabled() -> bool {
    cfg!(test) || std::env::var_os("LOOTINGGLASS_MOCK").is_some()
}

/// Stats as the PoE 1 trade API lists them: the number of their id where the recorded items
/// (`dev/fetch/`) carry them, so their mods match the filters made from these, and their text;
/// " (Local)" marks local mods. The PoE 2 API drops the leading "+" ("# to maximum Life"), which
/// the mock reproduces.
const STATS: &[(Option<&str>, &str)] = &[
    (Some("3299347043"), "+# to maximum Life"),
    (Some("1050105434"), "+# to maximum Mana"),
    (Some("2250533757"), "#% increased Movement Speed"),
    (Some("3372524247"), "+#% to Fire Resistance"),
    (Some("4220027924"), "+#% to Cold Resistance"),
    (Some("1671376347"), "+#% to Lightning Resistance"),
    (Some("2923486259"), "+#% to Chaos Resistance"),
    (None, "+#% to all Elemental Resistances"),
    (None, "+# to maximum Energy Shield"),
    (Some("4080418644"), "+# to Strength"),
    (None, "+# to Dexterity"),
    (None, "+# to Intelligence"),
    (None, "#% increased Physical Damage (Local)"),
    (None, "Adds # to # Fire Damage (Local)"),
    (None, "#% increased Attack Speed (Local)"),
    (None, "#% increased Cast Speed"),
    (None, "#% increased Spirit"),
    (None, "#% increased Presence Area of Effect"),
    (None, "Allies in your Presence deal #% increased Damage"),
    (None, "Allies in your Presence have #% increased Attack Speed"),
    (None, "+# to Level of all Minion Skills"),
    (None, "Grants Skill: Level # Skeletal Warrior Minion"),
    // A PoE 2 relic's mods (`dev/relic-poe2.txt`).
    (None, "#% increased Honour restored"),
    (None, "#% increased maximum Honour"),
    (None, "+#% to Fire and Cold Resistances"),
    (None, "Adds # Passive Skills"),
    (None, "# Added Passive Skills are Jewel Sockets"),
    (None, "1 Added Passive Skill is Prismatic Heart"),
    (None, "1 Added Passive Skill is Burning Bright"),
    // Map mods (`dev/map.txt` and one to mark), for the map check's stash search.
    (None, "Area has increased monster variety"),
    (None, "#% more Monster Life"),
    (None, "Area contains a Mirage"),
    (None, "#% increased Magic Monsters"),
    (None, "Monsters reflect #% of Elemental Damage"),
    // A blighted map's mods (`dev/map-blighted-rare.txt`). Its implicits, unmarked in that copy,
    // have no explicit stat here or on the trade site.
    (Some("349586058"), "Area has patches of Chilled Ground"),
    (Some("1890519597"), "#% increased Monster Damage"),
    (Some("124877078"), "Unique Boss deals #% increased Damage"),
    (Some("2109106920"), "Unique Boss has #% increased Attack and Cast Speed"),
    (Some("365540634"), "+#% Monster Chaos Resistance"),
    (Some("1054098949"), "+#% Monster Elemental Resistances"),
    // A PoE 2 waystone's "less" mod (`dev/waystone-poe2.txt`), listed only as "more".
    (None, "Players have #% more Cooldown Recovery Rate"),
    // PoE 2 tablet mods (`dev/tablet-*.txt`), worded as the trade site lists them.
    (None, "Breaches in Map have #% increased Pack Size"),
    (None, "Delirium Fog in Map applies #% increased Deliriousness to Players"),
    (None, "Breach Hives in Map have an additional wave of Hiveborn Monsters"),
    (None, "Unstable Breaches in Map take an additional second to collapse after timer is filled"),
    (None, "Unstable Breaches in Map spawn an additional Rare Monster when Stabilised"),
    (None, "Adds an Otherworldy Breach to a Map \n# use remaining"),
    // PoE 2 coin mods (`dev/coin-*.txt`). A belt's own charm slots are unlabelled, anything
    // else's "(Global)". The Far Shot stat came after the recorded lists; it's worded the way they
    // word other stats with numbers that don't roll ("Gain 0% to #% increased Movement Speed").
    (None, "#% increased Blind Effect"),
    (None, "#% increased Freeze Duration on Enemies"),
    (Some("2582079000"), "+# Charm Slot"),
    (Some("554899692"), "+# Charm Slot (Global)"),
    (
        None,
        "Projectiles deal 0% more Hit damage to targets in the first 3.5 metres of their movement, scaling up with distance travelled to reach #% after 7 metres",
    ),
    // PoE 1 map mods (`dev/map-juiced.txt`): "less" listed only as "more", "reduced" as
    // "increased", but for a few "reduced" stats of their own. The "increased Flask Charges" twin
    // is made up, to show that a listed "reduced" stat is matched as written before its twin.
    (Some("3667574329"), "Players have #% more Accuracy Rating"),
    (None, "Players have #% increased effect of Non-Curse Auras from Skills"),
    (None, "Players gain #% reduced Flask Charges"),
    (None, "Players gain #% increased Flask Charges"),
    // PoE 1 relic mods (`dev/relic.txt`) and a cluster jewel's "also grant" mod.
    (None, "Gain # Inspiration at the start of each Floor"),
    (None, "#% chance to Avoid Resolve loss from Enemy Hits"),
    (Some("1811604576"), "Added Small Passive Skills also grant: +#% to Chaos Resistance"),
    // A PoE 1 flask suffix (`dev/flask-immunity.txt`), one stat over two lines.
    (
        Some("182714578"),
        "Grants Immunity to Bleeding for # seconds if used while Bleeding\nGrants Immunity to Corrupted Blood for # seconds if used while affected by Corrupted Blood",
    ),
];
/// Option stats: listed with their numbers and a `|<option>` id, like the real data does.
const OPTION_STATS: &[(&str, &str, &str)] = &[
    ("enchant", "enchant.stat_3948993189|13", "Added Small Passive Skills grant: 12% increased Fire Damage"),
    (
        "enchant",
        "enchant.stat_3948993189|33",
        "Added Small Passive Skills grant: 12% increased Trap Damage\nAdded Small Passive Skills grant: 12% increased Mine Damage",
    ),
];
/// The trade API's "pseudo" group: ids and texts as the real `/data/stats` lists them. Both games
/// share most of them; only PoE 2 has the all-attributes total.
const PSEUDO: &[(&str, &str)] = &[
    ("pseudo_total_fire_resistance", "+#% total to Fire Resistance"),
    ("pseudo_total_cold_resistance", "+#% total to Cold Resistance"),
    ("pseudo_total_lightning_resistance", "+#% total to Lightning Resistance"),
    ("pseudo_total_chaos_resistance", "+#% total to Chaos Resistance"),
    ("pseudo_total_elemental_resistance", "+#% total Elemental Resistance"),
    ("pseudo_total_resistance", "+#% total Resistance"),
    ("pseudo_total_strength", "+# total to Strength"),
    ("pseudo_total_dexterity", "+# total to Dexterity"),
    ("pseudo_total_intelligence", "+# total to Intelligence"),
    ("pseudo_total_all_attributes", "+# total to all Attributes"),
    ("pseudo_total_life", "+# total maximum Life"),
    ("pseudo_total_mana", "+# total maximum Mana"),
    ("pseudo_total_energy_shield", "+# total maximum Energy Shield"),
];
const PSEUDO_POE2: &[(&str, &str)] = &[("pseudo_total_attributes", "+# total to Attributes")];
/// PoE 1 searches influences through pseudo stats.
const PSEUDO_POE1: &[(&str, &str)] = &[
    ("pseudo_has_shaper_influence", "Has Shaper Influence"),
    ("pseudo_has_elder_influence", "Has Elder Influence"),
    ("pseudo_has_crusader_influence", "Has Crusader Influence"),
    ("pseudo_has_redeemer_influence", "Has Redeemer Influence"),
    ("pseudo_has_hunter_influence", "Has Hunter Influence"),
    ("pseudo_has_warlord_influence", "Has Warlord Influence"),
];
const GROUPS: &[&str] = &["explicit", "implicit", "desecrated", "fractured", "crafted", "rune", "enchant", "skill", "sanctum"];
const BASES: &[&str] = &[
    "Slink Boots",
    "Dragonscale Boots",
    "Ezomyte Axe",
    "Rattling Sceptre",
    "Ruby Ring",
    "Astral Plate",
    "Two-Stone Ring",
    "Large Cluster Jewel",
    "Expert Hexer's Robe",
    "Prospero's Coin",
    "Urn Relic",
    "Bladefall",
];
/// (type, name, discriminator) of items listed under another's type, like transfigured gems.
const LISTED_AS: &[(&str, &str, &str)] = &[("Bladefall", "Bladefall of Trarthus", "alt_z")];
/// (amount, currency) for the fake listings, cheapest first.
const PRICES: &[(f64, &str)] = &[
    (1.0, "chaos"),
    (5.0, "chaos"),
    (12.0, "chaos"),
    (1.0, "divine"),
    (1.0, "divine"),
    (2.0, "divine"),
    (3.0, "divine"),
    (5.0, "divine"),
    (15.0, "divine"),
    (50.0, "divine"),
];

/// Canned response for a request, or `None` for an unknown endpoint.
pub fn response(method: &str, url: &str) -> Option<Value> {
    let path = url.split('?').next().unwrap_or(url);
    if url.contains("api.github.com") && path.ends_with("/releases/latest") {
        return Some(release());
    }
    if url.contains("poe.ninja") {
        return Some(ninja(url));
    }
    if url.contains("/api/currency-exchange") {
        return Some(exchange_history(path));
    }
    if path.ends_with("/data/leagues") {
        return Some(json!({ "result": [
            { "id": "Standard", "realm": "pc" },
            { "id": "Mock League", "realm": "pc" },
            { "id": "Standard", "realm": "poe2" },
            { "id": "Mock League", "realm": "poe2" },
        ]}));
    }
    if path.ends_with("/data/stats") {
        let poe2 = path.contains("/trade2/");
        let mut groups: Vec<Value> = GROUPS
            .iter()
            .map(|g| {
                let mut entries: Vec<Value> = STATS
                    .iter()
                    .enumerate()
                    .map(|(i, &(number, t))| {
                        let text = if poe2 { t.strip_prefix('+').unwrap_or(t) } else { t };
                        let id = number.map_or_else(|| format!("{g}.stat_mock{i}"), |n| format!("{g}.stat_{n}"));
                        json!({ "id": id, "text": text })
                    })
                    .collect();
                entries.extend(OPTION_STATS.iter().filter(|(og, ..)| og == g).map(|(_, id, text)| json!({ "id": id, "text": text })));
                json!({ "id": g, "entries": entries })
            })
            .collect();
        let pseudo: Vec<Value> = PSEUDO
            .iter()
            .chain(if poe2 { PSEUDO_POE2 } else { PSEUDO_POE1 })
            .map(|(id, text)| json!({ "id": format!("pseudo.{id}"), "text": text }))
            .collect();
        groups.insert(0, json!({ "id": "pseudo", "entries": pseudo }));
        return Some(json!({ "result": groups }));
    }
    if path.ends_with("/data/items") {
        let mut entries: Vec<Value> = BASES.iter().map(|b| json!({ "type": b })).collect();
        entries.extend(LISTED_AS.iter().map(|(kind, text, disc)| json!({ "type": kind, "text": text, "disc": disc })));
        return Some(json!({ "result": [{ "label": "Mock", "entries": entries }] }));
    }
    if path.ends_with("/data/static") {
        let entries: Vec<Value> = [("divine", "Divine Orb"), ("chaos", "Chaos Orb"), ("exalted", "Exalted Orb")]
            .iter()
            .map(|(id, text)| json!({ "id": id, "text": text }))
            .collect();
        return Some(json!({ "result": [{ "id": "Currency", "label": "Currency", "entries": entries }] }));
    }
    if method == "POST" && path.contains("/exchange/") {
        // Unsorted, like the real reply (an object keyed by listing id): units 15, 14, 16, 15.5, 17.
        let cur = if path.contains("/trade2/") { "exalted" } else { "chaos" };
        let result: serde_json::Map<String, Value> = [(30.0, 2.0, 12), (70.0, 5.0, 40), (16.0, 1.0, 3), (31.0, 2.0, 9), (17.0, 1.0, 100)]
            .iter()
            .enumerate()
            .map(|(i, (paid, got, stock))| {
                (
                    format!("ex{i}"),
                    json!({ "listing": { "offers": [{
                        "exchange": { "currency": cur, "amount": paid },
                        "item": { "currency": "mock", "amount": got, "stock": stock },
                    }]}}),
                )
            })
            .collect();
        return Some(json!({ "id": "mockex", "total": 5, "result": result }));
    }
    if method == "POST" && path.contains("/search/") {
        let ids: Vec<String> = (0..13).map(|i| format!("mock{i}")).collect();
        return Some(json!({ "id": "mock", "total": 13, "result": ids }));
    }
    if let Some(ids) = path.split("/fetch/").nth(1) {
        let items = fetched_items(if url.contains("realm=poe2") { Game::Poe2 } else { Game::Poe1 });
        let now = chrono::Utc::now();
        let result: Vec<Value> = ids
            .split(',')
            .filter_map(|id| id.strip_prefix("mock")?.parse::<usize>().ok())
            .map(|i| {
                let (amount, currency) = PRICES[i % PRICES.len()];
                // The cheapest was listed long ago: stale in a search that takes in-person sellers.
                let age = if i == 0 { chrono::Duration::days(84) } else { chrono::Duration::hours(7 * i as i64 + 3) };
                let indexed = now - age;
                json!({
                    "listing": {
                        "price": { "amount": amount, "currency": currency },
                        "account": { "name": format!("MockSeller#{}", 1000 + i * 37) },
                        "indexed": indexed.to_rfc3339(),
                    },
                    "item": listed_item(items, i),
                })
            })
            .collect();
        return Some(json!({ "result": result }));
    }
    None
}

/// Items the trade API returned for real searches (`dev/fetch/`, recorded with
/// `LOOTINGGLASS_HTTP_CACHE`, the listings' sellers left out).
static POE1_ITEMS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    [include_str!("../dev/fetch/poe1-rare-boots.json"), include_str!("../dev/fetch/poe1-unique.json")]
        .into_iter()
        .flat_map(|file| serde_json::from_str::<Vec<Value>>(file).unwrap())
        .collect()
});
static POE2_ITEMS: LazyLock<Vec<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../dev/fetch/poe2-rare-boots.json")).unwrap());

/// The items the trade API returned for real searches in `game`, which the mock lists in turn and
/// tests read as the trade API gives them: rare boots, then in PoE 1 Kaom's Heart.
pub fn fetched_items(game: Game) -> &'static [Value] {
    match game {
        Game::Poe1 => &POE1_ITEMS,
        Game::Poe2 => &POE2_ITEMS,
    }
}

/// The item of the `i`th listing. None of the recorded items is corrupted or unidentified, so the
/// fifth stands in for a corrupted one and the sixth for an unidentified one.
fn listed_item(items: &[Value], i: usize) -> Value {
    let mut item = items[i % items.len()].clone();
    match i {
        4 => item["corrupted"] = json!(true),
        5 => item["identified"] = json!(false),
        _ => {}
    }
    item
}

/// Latest GitHub release: the running version, or v99.0.0 with `LOOTINGGLASS_MOCK_UPDATE=1` so the
/// update notice can be seen.
fn release() -> Value {
    let v = if std::env::var_os("LOOTINGGLASS_MOCK_UPDATE").is_some() { "99.0.0" } else { env!("CARGO_PKG_VERSION") };
    let base = "https://github.com/looting-glass/desktop/releases";
    let assets: Vec<Value> = ["windows-x64-setup.exe", "windows-x64.zip", "x86_64.tar.gz"]
        .iter()
        .flat_map(|s| [format!("lootingglass-{v}-{s}"), format!("lootingglass-{v}-{s}.sha256")])
        .map(|n| json!({ "name": n, "browser_download_url": format!("{base}/download/v{v}/{n}") }))
        .collect();
    json!({
        "tag_name": format!("v{v}"),
        "html_url": format!("{base}/tag/v{v}"),
        "body": "## [99.0.0](https://example.invalid) (2026-11-21)\n\n## Features\n\n* **overlay:** a mock feature ([#99](https://example.invalid))\n\n## Bug Fixes\n\n* a mock fix",
        "assets": assets,
    })
}

/// GGG's Currency Exchange history for the hour the URL ends with, the same in both games and
/// every league. A divine trades for 400 exalted or 20 chaos, and a chaos for 18 exalted, so
/// exalted into divine gets about 11% more through chaos (400 / 18 / 20).
fn exchange_history(path: &str) -> Value {
    const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
    const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
    const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";
    let hour: u64 = path.rsplit('/').next().and_then(|h| h.parse().ok()).unwrap_or(0);
    let pairs = [(DIVINE, 1000.0, EXALTED, 400000.0), (EXALTED, 180000.0, CHAOS, 10000.0), (CHAOS, 20000.0, DIVINE, 1000.0)];
    let markets: Vec<Value> = ["Standard", "Mock League"]
        .iter()
        .flat_map(|league| {
            pairs.iter().map(move |(a, va, b, vb)| {
                json!({ "league": league, "market_id": format!("{a}|{b}"), "market_pair": [a, b],
                    "volume_traded": { *a: va, *b: vb } })
            })
        })
        .collect();
    json!({ "next_change_id": hour + 3600, "markets": markets })
}

/// poe.ninja exchange overview: a few currencies, priced in chaos (PoE 1) or exalted (PoE 2).
fn ninja(url: &str) -> Value {
    if !url.contains("type=Currency") {
        return json!({ "core": { "primary": "chaos", "rates": {} }, "items": [], "lines": [] });
    }
    let poe2 = url.contains("/poe2/");
    let (primary, rates, lines) = if poe2 {
        (
            "exalted",
            json!({ "divine": 0.0025, "chaos": 0.05 }),
            [("divine-orb", "Divine Orb", 400.0, 3.1), ("chaos-orb", "Chaos Orb", 20.0, -1.2), ("exalted-orb", "Exalted Orb", 1.0, 0.0)],
        )
    } else {
        (
            "chaos",
            json!({ "divine": 0.0055 }),
            [("divine-orb", "Divine Orb", 182.0, 2.4), ("chaos-orb", "Chaos Orb", 1.0, 0.0), ("exalted-orb", "Exalted Orb", 15.0, -4.0)],
        )
    };
    // No images: their paths are on GGG's image server, and mock runs stay off the network.
    let items: Vec<Value> = lines.iter().map(|(id, name, ..)| json!({ "id": id, "name": name })).collect();
    let lines: Vec<Value> =
        lines.iter().map(|(id, _, v, change)| json!({ "id": id, "primaryValue": v, "sparkline": { "totalChange": change } })).collect();
    json!({ "core": { "primary": primary, "rates": rates }, "items": items, "lines": lines })
}

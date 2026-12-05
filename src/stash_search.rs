//! A stash or vendor search (Ctrl+F in the game) that highlights the maps or waystones without any
//! of the player's deadly mods, so they can be run without checking them one by one.
//!
//! The search excludes each deadly mod by a part of its text, so the part must not be anywhere in
//! a safe map's text: not in another mod, a base name or the lines every map shows. Where it still
//! matches something (a word in a rare map's random name), that safe map just isn't highlighted;
//! a deadly one never is.

use crate::config::Game;
use crate::game_paste::{KEYS_LET_GO, Paste, Step};
use anyhow::{Result, bail};

/// The longest search the game takes: 250 characters in both. PoE 1's since 3.26 (it was 50);
/// PoE 2's since 0.4 (about 50 before), checked by typing into its stash search until it stopped.
pub fn limit(game: Game) -> usize {
    match game {
        Game::Poe1 | Game::Poe2 => 250,
    }
}

/// The part that excludes unidentified maps: their "Unidentified" line.
const UNIDENTIFIED: &str = "unid";

/// Shorter parts match too many rare maps' names.
const MIN_PART: usize = 3;

/// What maps and waystones show besides their mods and names (`dev/map.txt`, `dev/waystone-*.txt`),
/// which the game's search looks through too.
const MAP_LINES: &[&str] = &[
    "Item Class: Maps",
    "Item Class: Waystones",
    "Rarity: Normal",
    "Rarity: Magic",
    "Rarity: Rare",
    "Rarity: Unique",
    "Map (Tier",
    "Waystone (Tier",
    "Map Tier",
    "Atlas Drops",
    "Item Quantity",
    "Item Rarity",
    "Monster Pack Size",
    "Pack Size",
    "Monster Rarity",
    "Monster Effectiveness",
    "Monster Level",
    "Item Level",
    "Revives Available",
    "Waystone Drop Chance",
    "(augmented)",
    "Corrupted",
    "Unidentified",
    "Travel to a Map of this tier or lower by using this in a personal Map Device. Maps can only be used once.",
    "Can be used in a Map Device, allowing you to enter a Map. Waystones can only be used once.",
];

/// What `stash_search` made of the marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashSearch {
    /// The search to paste, such as `"!ref|h t"`; empty when nothing can be searched for.
    pub text: String,
    /// Deadly mods the search leaves out: past the game's length limit, with no part of their
    /// own, or not a mod the game knows (a mistyped mark).
    pub left_out: Vec<String>,
}

/// When to paste it isn't obvious: Ctrl+F only opens the game's search box, and the next price
/// check replaces the clipboard.
pub const HOW_TO: &str = "It's on your clipboard now. In the stash, press Ctrl+F, then Ctrl+V to paste it: every map or \
     waystone that lights up has none of your deadly mods. Paste it before your next price check, which copies over it.";
const WHY_LEFT_OUT: &str = "There's no room for it, it has no words of its own, or it isn't a mod the game knows";

impl StashSearch {
    /// The search for no deadly mods: nothing to search for, nothing left out.
    pub fn none() -> StashSearch {
        StashSearch { text: String::new(), left_out: Vec::new() }
    }

    /// What's wrong with the search, if anything: there's none, or it leaves deadly mods out.
    pub fn notice(&self) -> String {
        let left_out = self.left_out.join(", ");
        match (self.text.is_empty(), self.left_out.is_empty()) {
            (true, true) => "Mark a mod as deadly to make a search.".into(),
            (true, false) => format!("None of your deadly mods can be searched for: {left_out}. {WHY_LEFT_OUT}."),
            (false, true) => String::new(),
            (false, false) => format!("Not in it: {left_out}. {WHY_LEFT_OUT}."),
        }
    }
}

/// The paste that puts `search` into the stash's (or a vendor's) open search box, replacing what's
/// there, or why there's nothing to paste. No Enter: the box searches as it's typed in.
pub fn paste(search: &StashSearch) -> Result<Paste> {
    if search.text.is_empty() {
        bail!("{}", search.notice());
    }
    Ok(Paste { text: search.text.clone(), steps: vec![Step::Wait(KEYS_LET_GO), Step::SelectAll, Step::Paste] })
}

/// A search excluding every `deadly` mod (templates such as "Monsters reflect #% of Elemental
/// Damage") by the shortest part of its text that's in no safe map's text: the other `mods` the
/// game knows, the `names` of bases and the lines every map shows. At most `limit` characters.
pub fn stash_search(deadly: &[String], mods: &[impl AsRef<str>], names: &[impl AsRef<str>], limit: usize) -> StashSearch {
    // The game's search ignores case, so compare in lower case.
    let deadly_lower: Vec<String> = deadly.iter().map(|t| t.to_lowercase()).collect();
    let mods_lower: Vec<String> = mods.iter().map(|m| m.as_ref().to_lowercase()).collect();
    // One text to look in, a line each: a part has no line break, so it can't match across two.
    let safe: String = mods_lower
        .iter()
        .filter(|m| !deadly_lower.contains(m))
        .cloned()
        .chain(names.iter().map(|n| n.as_ref().to_lowercase()))
        .chain(MAP_LINES.iter().map(|l| l.to_lowercase()))
        .collect::<Vec<_>>()
        .join("\n");
    // Unidentified maps hide their mods, so no deadly mod's part can rule them out: they're excluded
    // whenever anything is ("Unidentified" is in MAP_LINES, so no mod's part is "unid").
    let mut parts: Vec<String> = vec![UNIDENTIFIED.to_string()];
    let mut left_out = Vec::new();
    for (template, lower) in deadly.iter().zip(&deadly_lower) {
        // A mark the game doesn't know would get a part no real map has, and leave deadly ones lit.
        let part = is_known(lower, &mods_lower).then(|| shortest_part(lower, &safe)).flatten();
        match part {
            Some(part) if parts.contains(&part) => {}
            // The part and the `|` before it.
            Some(part) if search_len(&parts) + 1 + part.len() <= limit => parts.push(part),
            _ => left_out.push(template.clone()),
        }
    }
    let text = if parts.len() == 1 { String::new() } else { format!("\"!{}\"", parts.join("|")) };
    StashSearch { text, left_out }
}

/// Whether `mod_text` (lower case) is one of the game's `mods`. The trade site words a "less" or
/// "reduced" mod as its "more" or "increased" stat with a negative value: an item's "Players have
/// 25% less Cooldown Recovery Rate" is the stat "Players have #% more Cooldown Recovery Rate".
fn is_known(mod_text: &str, mods: &[String]) -> bool {
    let as_stat = mod_text.replace(" less ", " more ").replace(" reduced ", " increased ");
    mods.iter().any(|m| *m == mod_text || *m == as_stat)
}

/// How long the search for `parts` is: `"!a|b"` around them.
fn search_len(parts: &[String]) -> usize {
    "\"!\"".len() + parts.iter().map(String::len).sum::<usize>() + parts.len().saturating_sub(1)
}

/// The shortest part of `template` (the earliest of equals) that `safe` doesn't contain: letters
/// and inner spaces only, which the game's search takes literally (it reads `+`, `(` and `.` as
/// patterns, and the template's `#` stands for numbers).
fn shortest_part(template: &str, safe: &str) -> Option<String> {
    let chars: Vec<char> = template.chars().collect();
    (MIN_PART..=chars.len()).find_map(|len| {
        chars.windows(len).find_map(|w| {
            let literal = w.iter().all(|c| c.is_ascii_alphabetic() || *c == ' ') && w[0] != ' ' && w[len - 1] != ' ';
            let part: String = w.iter().collect();
            (literal && !safe.contains(&part)).then_some(part)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few PoE 1 map mods, as the trade site's stats name them.
    const MODS: &[&str] = &[
        "Monsters reflect #% of Elemental Damage",
        "Monsters reflect #% of Physical Damage",
        "Players are Cursed with Temporal Chains",
        "Players are Cursed with Enfeeble",
        "Players have #% less Recovery Rate of Life and Energy Shield",
        "#% more Monster Life",
        "Area contains a Mirage",
    ];
    const NAMES: &[&str] = &["Temple Map", "Waystone"];

    fn marks(templates: &[&str]) -> Vec<String> {
        templates.iter().map(|t| t.to_string()).collect()
    }

    fn search(deadly: &[&str]) -> StashSearch {
        stash_search(&marks(deadly), MODS, NAMES, 250)
    }

    #[test]
    fn one_deadly_mod_by_the_shortest_part_only_it_has() {
        // Every three letters of "players are cursed with" are in Enfeeble's curse, and "h t"
        // (wit-h t-emporal) is the first part nothing safe has.
        assert_eq!(search(&["Players are Cursed with Temporal Chains"]), StashSearch { text: r#""!unid|h t""#.into(), left_out: vec![] });
    }

    #[test]
    fn no_deadly_marks_no_search() {
        assert_eq!(search(&[]), StashSearch { text: String::new(), left_out: vec![] });
    }

    #[test]
    fn several_deadly_mods_in_one_search() {
        // "mon" is in Monsters, "mor" (more) in nothing safe: "or" in Corrupted is too short to count.
        assert_eq!(search(&["Players are Cursed with Temporal Chains", "#% more Monster Life"]).text, r#""!unid|h t|mor""#);
    }

    #[test]
    fn mods_that_share_words_can_share_a_part() {
        // With both reflects deadly, "ref" is safe to exclude, and once is enough.
        let both = search(&["Monsters reflect #% of Elemental Damage", "Monsters reflect #% of Physical Damage"]);
        assert_eq!(both.text, r#""!unid|ref""#);
    }

    #[test]
    fn parts_avoid_the_lines_and_names_of_safe_maps() {
        // "mp" (Te-mp-oral) is in no other mod, but in every Temple Map; "or" is in Corrupted.
        for deadly in MODS {
            let found = search(&[deadly]);
            let part = found.text.trim_matches('"').trim_start_matches('!').trim_start_matches("unid|");
            assert!(part.len() >= MIN_PART, "{deadly}: {part:?}");
            for safe in MODS.iter().filter(|m| *m != deadly).chain(NAMES).chain(MAP_LINES) {
                assert!(!safe.to_lowercase().contains(part), "{deadly}: {part} is in {safe}");
            }
        }
    }

    #[test]
    fn parts_are_letters_the_search_takes_literally() {
        // The game's search reads `+`, `(` and `.` as patterns; this mod has to go by its words.
        let mods = ["+#% Monster Elemental Resistances", "Monsters have #% increased Critical Hit Chance"];
        let found = stash_search(&marks(&["+#% Monster Elemental Resistances"]), &mods, NAMES, 250);
        let part = found.text.trim_matches('"').trim_start_matches('!').trim_start_matches("unid|");
        assert!(!part.is_empty() && part.chars().all(|c| c.is_ascii_alphabetic() || c == ' '), "{}", found.text);
    }

    #[test]
    fn unidentified_maps_are_never_highlighted() {
        // Their mods are hidden, so no part of a deadly one can rule them out.
        let found = search(&["#% more Monster Life"]);
        assert!(found.text.starts_with(r#""!unid|"#), "{}", found.text);
        assert_eq!(search(&[]).text, "", "no search, no exclusion");
    }

    #[test]
    fn a_less_mod_is_known_by_its_more_stat() {
        // The trade site has "more" stats and stores "less" as a negative value; the item says "less".
        let mods = ["Players have #% more Cooldown Recovery Rate", "Monsters are Armoured"];
        let found = stash_search(&marks(&["Players have #% less Cooldown Recovery Rate"]), &mods, NAMES, 250);
        assert!(found.left_out.is_empty(), "{found:?}");
        let part = found.text.trim_matches('"').trim_start_matches('!').trim_start_matches("unid|");
        assert!(!"players have #% more cooldown recovery rate".contains(part), "a map with more cooldown recovery stays lit: {part}");
    }

    #[test]
    fn a_mark_the_game_doesnt_know_is_left_out() {
        let found = search(&["Monsters reflect #% of Chaos Damage"]);
        assert_eq!(found, StashSearch { text: String::new(), left_out: marks(&["Monsters reflect #% of Chaos Damage"]) });
    }

    #[test]
    fn marks_past_the_limit_are_left_out() {
        let deadly = marks(&["Players are Cursed with Temporal Chains", "#% more Monster Life"]);
        // `"!unid|h t|mor"` is 15 characters; `"!unid|h t"` is 11.
        let found = stash_search(&deadly, MODS, NAMES, 14);
        assert_eq!(found, StashSearch { text: r#""!unid|h t""#.into(), left_out: marks(&["#% more Monster Life"]) });
        assert!(stash_search(&deadly, MODS, NAMES, 15).left_out.is_empty(), "exactly the limit fits");
    }

    #[test]
    fn a_mod_inside_a_safe_one_cant_be_told_apart() {
        let mods = ["Area contains a Mirage", "Area contains a Mirage of Kalandra"];
        let found = stash_search(&marks(&["Area contains a Mirage"]), &mods, NAMES, 250);
        assert_eq!(found, StashSearch { text: String::new(), left_out: marks(&["Area contains a Mirage"]) });
    }

    #[test]
    fn pasting_replaces_whats_in_the_search_box_without_pressing_enter() {
        use crate::game_paste::{KEYS_LET_GO, Step};
        let found = search(&["Players are Cursed with Temporal Chains"]);
        let pasted = paste(&found).unwrap();
        assert_eq!(pasted.text, found.text);
        // The box searches as it's typed in; Enter would do nothing there, or close it.
        assert_eq!(pasted.steps, [Step::Wait(KEYS_LET_GO), Step::SelectAll, Step::Paste]);
    }

    #[test]
    fn nothing_is_pasted_without_a_search_and_it_says_why() {
        let e = paste(&search(&[])).unwrap_err().to_string();
        assert_eq!(e, "Mark a mod as deadly to make a search.");
    }

    #[test]
    fn notice_says_why_theres_no_search_and_what_it_leaves_out() {
        assert_eq!(search(&[]).notice(), "Mark a mod as deadly to make a search.");
        assert_eq!(search(&["Players are Cursed with Temporal Chains"]).notice(), "", "nothing wrong to say");
        let short = stash_search(&marks(&["Players are Cursed with Temporal Chains", "#% more Monster Life"]), MODS, NAMES, 14);
        assert_eq!(short.notice(), format!("Not in it: #% more Monster Life. {WHY_LEFT_OUT}."));
        assert_eq!(
            search(&["Monsters reflect #% of Chaos Damage"]).notice(),
            format!("None of your deadly mods can be searched for: Monsters reflect #% of Chaos Damage. {WHY_LEFT_OUT}.")
        );
    }
}

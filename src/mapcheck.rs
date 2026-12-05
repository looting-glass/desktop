//! Map check (PoE 1 maps, PoE 2 waystones): a map's mods, coloured by how the player marked them
//! (deadly / annoying / unmarked). Marks are mod templates stored per game, in the config's
//! `[poe1.map_check]` and `[poe2.map_check]`.

use crate::config::MapMarks;
use crate::item::Item;
use crate::stash_search::{HOW_TO, StashSearch};
use anyhow::Context;
use serde::Serialize;

/// How the player marked a map mod. Serialized as its name, which the overlay colours by and
/// sends back when a mod is clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(into = "&'static str")]
pub enum MarkLevel {
    Unmarked,
    Annoying,
    Deadly,
}

impl MarkLevel {
    const ALL: [Self; 3] = [Self::Unmarked, Self::Annoying, Self::Deadly];

    fn name(self) -> &'static str {
        match self {
            Self::Unmarked => "",
            Self::Annoying => "annoying",
            Self::Deadly => "deadly",
        }
    }
}

impl From<MarkLevel> for &'static str {
    fn from(level: MarkLevel) -> Self {
        level.name()
    }
}

impl std::str::FromStr for MarkLevel {
    type Err = anyhow::Error;

    fn from_str(name: &str) -> anyhow::Result<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name).with_context(|| format!("no mark level named {name:?}"))
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct MapMod {
    pub text: String,
    /// What a mark is stored as: the text with numbers replaced by `#`.
    pub template: String,
    pub level: MarkLevel,
}

/// What the overlay shows for a map check.
#[derive(Debug, Serialize, PartialEq)]
pub struct MapView {
    /// Item class for the overlay header ("Maps").
    pub class: String,
    pub tier: Option<u32>,
    /// Area bonuses as ("Atlas Drops", 46).
    pub bonuses: Vec<(String, u32)>,
    pub corrupted: bool,
    pub mods: Vec<MapMod>,
    pub deadly: usize,
    pub annoying: usize,
}

/// The map check as the overlay shows it.
#[derive(Debug, PartialEq, Serialize)]
pub struct MapCheck {
    #[serde(flatten)]
    view: MapView,
    /// The stash search from the deadly marks; `None` while it's being built.
    search: Option<SearchView>,
}

/// A stash search as the windows show it.
#[derive(Debug, PartialEq, Serialize)]
pub struct SearchView {
    text: String,
    /// What to do with it once copied (`stash_search::HOW_TO`).
    how_to: &'static str,
    notice: String,
    /// The notice is a warning: the search leaves deadly mods out, or couldn't be built.
    warn: bool,
}

impl MapCheck {
    pub fn new(item: &Item, marks: &MapMarks, search: Option<SearchView>) -> MapCheck {
        MapCheck { view: view(item, marks), search }
    }
}

impl SearchView {
    pub fn of(search: anyhow::Result<StashSearch>) -> SearchView {
        match search {
            Ok(search) => SearchView { notice: search.notice(), warn: !search.left_out.is_empty(), text: search.text, how_to: HOW_TO },
            Err(e) => SearchView {
                text: String::new(),
                how_to: HOW_TO,
                notice: format!("Couldn't build the stash search: {e:#}"),
                warn: true,
            },
        }
    }
}

pub fn level_of(template: &str, marks: &MapMarks) -> MarkLevel {
    if marks.deadly.iter().any(|t| t == template) {
        MarkLevel::Deadly
    } else if marks.annoying.iter().any(|t| t == template) {
        MarkLevel::Annoying
    } else {
        MarkLevel::Unmarked
    }
}

pub fn view(item: &Item, marks: &MapMarks) -> MapView {
    let info = item.map.clone().unwrap_or_default();
    let mods: Vec<MapMod> = item
        .mods
        .iter()
        .map(|m| MapMod { text: m.text.clone(), template: m.template.clone(), level: level_of(&m.template, marks) })
        .collect();
    MapView {
        class: item.class.clone(),
        tier: info.tier,
        bonuses: info.bonuses,
        corrupted: item.corrupted,
        deadly: mods.iter().filter(|m| m.level == MarkLevel::Deadly).count(),
        annoying: mods.iter().filter(|m| m.level == MarkLevel::Annoying).count(),
        mods,
    }
}

/// Set a mod's mark; `Unmarked` clears it.
pub fn mark(marks: &mut MapMarks, template: &str, level: MarkLevel) {
    marks.deadly.retain(|t| t != template);
    marks.annoying.retain(|t| t != template);
    match level {
        MarkLevel::Deadly => marks.deadly.push(template.to_string()),
        MarkLevel::Annoying => marks.annoying.push(template.to_string()),
        MarkLevel::Unmarked => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::parse;

    #[test]
    fn marks_colour_every_roll_of_a_mod() {
        let map = parse(include_str!("../dev/map.txt")).unwrap();
        let mut marks = MapMarks::default();
        mark(&mut marks, "#% more Monster Life", MarkLevel::Deadly);
        mark(&mut marks, "Area contains a Mirage", MarkLevel::Annoying);
        let v = view(&map, &marks);
        assert_eq!((v.tier, v.bonuses.len()), (Some(12), 3));
        let levels: Vec<MarkLevel> = v.mods.iter().map(|m| m.level).collect();
        assert_eq!(levels, vec![MarkLevel::Unmarked, MarkLevel::Deadly, MarkLevel::Annoying, MarkLevel::Unmarked]);
        assert_eq!((v.deadly, v.annoying), (1, 1));
        assert_eq!(v.mods[1].text, "44% more Monster Life");
    }

    #[test]
    fn waystone_mods_are_marked_the_same_way() {
        let waystone = parse(include_str!("../dev/waystone-poe2.txt")).unwrap();
        let mut marks = MapMarks::default();
        mark(&mut marks, "+#% Monster Elemental Resistances", MarkLevel::Deadly);
        mark(&mut marks, "Monsters have #% increased Attack, Cast and Movement Speed", MarkLevel::Annoying);
        let v = view(&waystone, &marks);
        assert_eq!((v.class.as_str(), v.tier, v.corrupted), ("Waystones", Some(15), true));
        assert_eq!(v.mods.len(), 9, "{:?}", v.mods.iter().map(|m| &m.template).collect::<Vec<_>>());
        assert_eq!((v.deadly, v.annoying), (1, 1));
        assert_eq!(v.mods.last().map(|m| (m.text.as_str(), m.level)), Some(("+30% Monster Elemental Resistances", MarkLevel::Deadly)));
    }

    #[test]
    fn re_marking_moves_and_clears() {
        let t = "Players are Cursed with Enfeeble";
        let mut marks = MapMarks::default();
        mark(&mut marks, t, MarkLevel::Annoying);
        mark(&mut marks, t, MarkLevel::Deadly);
        assert_eq!((marks.deadly.len(), marks.annoying.len()), (1, 0));
        mark(&mut marks, t, MarkLevel::Unmarked);
        assert_eq!(marks, MapMarks::default());
    }

    #[test]
    fn levels_have_the_names_the_overlay_sends_and_colours_by() {
        assert_eq!(serde_json::to_string(&MarkLevel::ALL).unwrap(), r#"["","annoying","deadly"]"#);
        assert_eq!(["", "annoying", "deadly"].map(|name| name.parse::<MarkLevel>().unwrap()), MarkLevel::ALL);
        assert!("Deadly".parse::<MarkLevel>().is_err());
    }

    fn stash_search(text: &str, left_out: &[&str]) -> StashSearch {
        StashSearch { text: text.into(), left_out: left_out.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn a_search_that_leaves_mods_out_or_failed_is_a_warning() {
        assert!(!SearchView::of(Ok(stash_search("\"!emp\"", &[]))).warn);
        assert!(SearchView::of(Ok(stash_search("\"!emp\"", &["#% more Monster Life"]))).warn, "left a deadly mod out");
        let failed = SearchView::of(Err(anyhow::anyhow!("trade data unavailable")));
        assert!(failed.warn && failed.text.is_empty());
        assert_eq!(failed.notice, "Couldn't build the stash search: trade data unavailable");
    }
}

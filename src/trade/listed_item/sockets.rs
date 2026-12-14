//! A listed item's sockets, which mean something different in each game. PoE 1's take skill gems:
//! each has a colour, and linked sockets let gems support each other, so a 6-link is worth far
//! more than the same item unlinked. PoE 2's are augment sockets (up to six on a body armour, as
//! many as two on boots): they have no colour and no links, and what counts is what's in them,
//! a rune, soul core or talisman, or nothing yet.

use super::{array, text};
use crate::config::Game;
use serde::Serialize;
use serde_json::Value;

/// An item's sockets, as its game has them.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Sockets {
    /// No sockets, or none the reply gives.
    #[default]
    None,
    /// PoE 1: the colours ("R", "G", "B", "W", "A" for abyss, "DV" for delve) in groups of
    /// linked sockets, in the item's order: [["W", "W"], ["W"]] reads "W-W W".
    Linked { groups: Vec<Vec<String>> },
    /// PoE 2: each augment socket in order, with what's in it.
    Augment { slots: Vec<Augment> },
}

/// One of a PoE 2 item's augment sockets.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Augment {
    /// "Lesser Desert Rune", or empty while the socket is empty.
    pub name: String,
    /// The augment's art on GGG's image server, or empty for none.
    pub icon: String,
}

impl Sockets {
    /// The sockets of a fetched `item` from `game`: its `sockets` and, in PoE 2, its
    /// `socketedItems`, each naming the `socket` it's in.
    pub fn parse(item: &Value, game: Game) -> Sockets {
        match game {
            Game::Poe1 => Sockets::linked(item),
            Game::Poe2 => Sockets::augment(item),
        }
    }

    /// PoE 1's sockets in their linked groups: each reply's socket names its `group`, and the
    /// sockets of one group are linked.
    fn linked(item: &Value) -> Sockets {
        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut last_group = None;
        for socket in array(&item["sockets"]) {
            // A socket without a colour isn't one of PoE 1's; leave it out.
            let Some(colour) = socket["sColour"].as_str() else { continue };
            let group = socket["group"].as_u64();
            match groups.last_mut() {
                Some(linked) if group.is_some() && group == last_group => linked.push(colour.into()),
                _ => groups.push(vec![colour.into()]),
            }
            last_group = group;
        }
        if groups.is_empty() { Sockets::None } else { Sockets::Linked { groups } }
    }

    /// PoE 2's augment sockets, each with the socketed item that names it as its `socket`.
    fn augment(item: &Value) -> Sockets {
        let socketed: Vec<&Value> = array(&item["socketedItems"]).collect();
        let slots: Vec<Augment> = array(&item["sockets"])
            .enumerate()
            .map(|(i, _)| {
                socketed
                    .iter()
                    .find(|a| a["socket"].as_u64() == Some(i as u64))
                    .map(|a| Augment { name: text(&a["typeLine"]), icon: a["icon"].as_str().unwrap_or_default().into() })
                    .unwrap_or_default()
            })
            .collect();
        if slots.is_empty() { Sockets::None } else { Sockets::Augment { slots } }
    }

    /// What the sockets come to, in a few words: "4 sockets · 4-link" in PoE 1, where the
    /// longest link is what buyers look for; "1 of 2 filled" in PoE 2. Empty for none.
    pub fn summary(&self) -> String {
        match self {
            Sockets::None => String::new(),
            Sockets::Linked { groups } => {
                let count: usize = groups.iter().map(Vec::len).sum();
                let sockets = if count == 1 { "1 socket".to_string() } else { format!("{count} sockets") };
                match groups.iter().map(Vec::len).max() {
                    Some(links) if links > 1 => format!("{sockets} · {links}-link"),
                    _ => sockets,
                }
            }
            Sockets::Augment { slots } => {
                let filled = slots.iter().filter(|slot| !slot.name.is_empty()).count();
                format!("{filled} of {} filled", slots.len())
            }
        }
    }
}

/// Linked sockets from their colours, group by group, for tests: `linked(&[&["W", "W"], &["W"]])`.
#[cfg(test)]
pub(super) fn linked(groups: &[&[&str]]) -> Sockets {
    Sockets::Linked { groups: groups.iter().map(|g| g.iter().map(|c| c.to_string()).collect()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn poe1_sockets_keep_their_colours_in_linked_groups() {
        let item = json!({ "sockets": [
            { "group": 0, "sColour": "R" }, { "group": 0, "sColour": "G" }, { "group": 1, "sColour": "B" },
            { "group": 2, "sColour": "W" }, { "group": 2, "sColour": "A" },
        ] });
        assert_eq!(Sockets::parse(&item, Game::Poe1), linked(&[&["R", "G"], &["B"], &["W", "A"]]));
    }

    #[test]
    fn poe1_sockets_without_a_colour_or_group_are_not_linked_to_anything() {
        let item = json!({ "sockets": [{ "sColour": "R" }, { "sColour": "G" }, { "group": 0 }] });
        assert_eq!(Sockets::parse(&item, Game::Poe1), linked(&[&["R"], &["G"]]));
        assert_eq!(Sockets::parse(&json!({ "sockets": [{ "group": 0 }] }), Game::Poe1), Sockets::None);
    }

    #[test]
    fn poe2_sockets_hold_what_was_socketed_in_them() {
        // As the recorded boots, with a second socket left empty and an augment out of order.
        let item = json!({
            "sockets": [{ "group": 0, "type": "rune" }, { "group": 0, "type": "rune" }, { "group": 0, "type": "rune" }],
            "socketedItems": [
                { "typeLine": "Soul Core of Tacati", "icon": "https://web.poecdn.com/core.png", "socket": 2 },
                { "typeLine": "Lesser Desert Rune", "icon": "https://web.poecdn.com/rune.png", "socket": 0 },
            ],
        });
        let Sockets::Augment { slots } = Sockets::parse(&item, Game::Poe2) else { panic!("augment sockets") };
        let names: Vec<&str> = slots.iter().map(|slot| slot.name.as_str()).collect();
        assert_eq!(names, ["Lesser Desert Rune", "", "Soul Core of Tacati"]);
        assert_eq!(slots[0].icon, "https://web.poecdn.com/rune.png");
    }

    #[test]
    fn no_sockets_is_none_in_either_game() {
        for game in Game::ALL {
            assert_eq!(Sockets::parse(&json!({}), game), Sockets::None);
            assert_eq!(Sockets::parse(&json!({ "sockets": "none" }), game), Sockets::None);
        }
    }

    #[test]
    fn the_summary_names_the_longest_link_or_how_many_are_filled() {
        assert_eq!(linked(&[&["W", "W", "W", "W"]]).summary(), "4 sockets · 4-link");
        assert_eq!(linked(&[&["R", "G"], &["B"]]).summary(), "3 sockets · 2-link");
        assert_eq!(linked(&[&["R"], &["B"]]).summary(), "2 sockets", "nothing linked");
        assert_eq!(linked(&[&["R"]]).summary(), "1 socket");
        let slots = vec![Augment { name: "Lesser Desert Rune".into(), icon: String::new() }, Augment::default()];
        assert_eq!(Sockets::Augment { slots }.summary(), "1 of 2 filled");
        assert_eq!(Sockets::None.summary(), "");
    }
}

//! A listed item's sockets, which mean something different in each game. PoE 1's take skill gems:
//! each has a colour, and linked sockets let gems support each other, so a 6-link is worth far
//! more than the same item unlinked. PoE 2's are augment sockets (up to six on a body armour, as
//! many as two on boots): they have no colour and no links, and what counts is what's in them,
//! a rune, soul core or talisman, or nothing yet.

use super::{array, text};
use crate::config::Game;
use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};
use serde_json::Value;

/// An item's sockets, as its game has them.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Sockets {
    /// No sockets, or none the reply gives.
    #[default]
    None,
    /// PoE 1: each socket in the item's order, placed on the item as the game draws it.
    Linked {
        /// How many sockets fit across: the item's width in inventory cells, 1 or 2.
        columns: u32,
        sockets: Vec<LinkedSocket>,
    },
    /// PoE 2: each augment socket in order, with what's in it.
    Augment { slots: Vec<Augment> },
}

/// One of a PoE 1 item's sockets, where it sits on the item and whether it's linked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinkedSocket {
    pub colour: SocketColour,
    pub row: u32,
    pub column: u32,
    /// Where the socket before it is, where the two are linked; `None` where they aren't.
    pub link: Option<Toward>,
}

/// A PoE 1 socket's colour, which says what gems fit in it. Written for QML as its name and fill:
/// `{ "name": "Red socket", "fill": "#c0392b" }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketColour {
    Red,
    Green,
    Blue,
    /// Takes any gem.
    White,
    /// Takes an abyss jewel.
    Abyss,
    /// Takes a delve resonator.
    Delve,
}

impl SocketColour {
    const ALL: [SocketColour; 6] =
        [SocketColour::Red, SocketColour::Green, SocketColour::Blue, SocketColour::White, SocketColour::Abyss, SocketColour::Delve];

    /// The colour of a reply's `sColour`: "R", "G", "B", "W", "A" or "DV".
    fn from_letter(letter: &str) -> Option<SocketColour> {
        SocketColour::ALL.into_iter().find(|colour| colour.letter() == letter)
    }

    fn letter(self) -> &'static str {
        match self {
            SocketColour::Red => "R",
            SocketColour::Green => "G",
            SocketColour::Blue => "B",
            SocketColour::White => "W",
            SocketColour::Abyss => "A",
            SocketColour::Delve => "DV",
        }
    }

    /// "Red socket", for the socket's tooltip and screen readers.
    pub fn name(self) -> &'static str {
        match self {
            SocketColour::Red => "Red socket",
            SocketColour::Green => "Green socket",
            SocketColour::Blue => "Blue socket",
            SocketColour::White => "White socket",
            SocketColour::Abyss => "Abyss socket",
            SocketColour::Delve => "Delve socket",
        }
    }

    /// The game's own colour for the socket. It says what gems fit, so like the item's art it stays
    /// the same in every theme.
    pub fn fill(self) -> &'static str {
        match self {
            SocketColour::Red => "#c0392b",
            SocketColour::Green => "#5a9e32",
            SocketColour::Blue => "#3f6fd1",
            SocketColour::White => "#e6e6e6",
            SocketColour::Abyss => "#2b2b38",
            SocketColour::Delve => "#8a6a3b",
        }
    }
}

impl Serialize for SocketColour {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut colour = serializer.serialize_struct("SocketColour", 2)?;
        colour.serialize_field("name", self.name())?;
        colour.serialize_field("fill", self.fill())?;
        colour.end()
    }
}

/// Which way a socket's link runs to the socket before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Toward {
    Left,
    Right,
    Up,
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

    /// PoE 1's sockets: each reply's socket names its `group`, and the sockets of one group are
    /// linked. The item's width (`w`) says how they sit on it.
    fn linked(item: &Value) -> Sockets {
        let mut groups: Vec<Vec<SocketColour>> = Vec::new();
        let mut last_group = None;
        for socket in array(&item["sockets"]) {
            // A socket without one of PoE 1's colours isn't one of its sockets; leave it out.
            let Some(colour) = socket["sColour"].as_str().and_then(SocketColour::from_letter) else { continue };
            let group = socket["group"].as_u64();
            match groups.last_mut() {
                Some(linked) if group.is_some() && group == last_group => linked.push(colour),
                _ => groups.push(vec![colour]),
            }
            last_group = group;
        }
        let columns = item["w"].as_u64().map_or(2, |w| w.clamp(1, 2) as u32);
        if groups.is_empty() { Sockets::None } else { placed(groups, columns) }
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
            Sockets::Linked { sockets, .. } => {
                let count = if sockets.len() == 1 { "1 socket".to_string() } else { format!("{} sockets", sockets.len()) };
                let longest_link = sockets
                    .iter()
                    .scan(0, |run, socket| {
                        *run = if socket.link.is_some() { *run + 1 } else { 1 };
                        Some(*run)
                    })
                    .max()
                    .unwrap_or(0);
                if longest_link > 1 { format!("{count} · {longest_link}-link") } else { count }
            }
            Sockets::Augment { slots } => {
                let filled = slots.iter().filter(|slot| !slot.name.is_empty()).count();
                format!("{filled} of {} filled", slots.len())
            }
        }
    }
}

/// PoE 1 sockets, given as groups of linked colours, placed as the game draws them on an item
/// `columns` wide: left to right on the first row, back right to left on the next, and so on, so
/// each socket sits beside or under the one before it. A 2-wide chest's six sockets:
///
/// ```text
/// 1 - 2
///     |
/// 4 - 3
/// |
/// 5 - 6
/// ```
fn placed(groups: Vec<Vec<SocketColour>>, columns: u32) -> Sockets {
    let mut sockets: Vec<LinkedSocket> = Vec::new();
    for group in groups {
        for (in_group, colour) in group.into_iter().enumerate() {
            let i = sockets.len() as u32;
            let row = i / columns;
            let across = i % columns;
            let column = if row.is_multiple_of(2) { across } else { columns - 1 - across };
            let link = (in_group > 0).then(|| match sockets.last() {
                Some(before) if before.row == row && before.column < column => Toward::Left,
                Some(before) if before.row == row => Toward::Right,
                _ => Toward::Up,
            });
            sockets.push(LinkedSocket { colour, row, column, link });
        }
    }
    Sockets::Linked { columns, sockets }
}

/// Linked sockets on a 2-wide item from their colours' letters, group by group, for tests:
/// `linked(&[&["W", "W"], &["W"]])`.
#[cfg(test)]
pub(super) fn linked(groups: &[&[&str]]) -> Sockets {
    placed(groups.iter().map(|g| g.iter().map(|c| SocketColour::from_letter(c).unwrap()).collect()).collect(), 2)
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
        let item = json!({ "sockets": [{ "sColour": "R" }, { "sColour": "G" }, { "group": 0 }, { "group": 0, "sColour": "X" }] });
        assert_eq!(Sockets::parse(&item, Game::Poe1), linked(&[&["R"], &["G"]]), "no colour, or none of PoE 1's");
        assert_eq!(Sockets::parse(&json!({ "sockets": [{ "group": 0 }] }), Game::Poe1), Sockets::None);
    }

    #[test]
    fn a_socket_colour_reaches_qml_as_its_name_and_the_games_colour() {
        let colours: Vec<(&str, &str)> = ["R", "G", "B", "W", "A", "DV"]
            .into_iter()
            .map(|letter| SocketColour::from_letter(letter).unwrap())
            .map(|colour| (colour.name(), colour.fill()))
            .collect();
        assert_eq!(
            colours,
            [
                ("Red socket", "#c0392b"),
                ("Green socket", "#5a9e32"),
                ("Blue socket", "#3f6fd1"),
                ("White socket", "#e6e6e6"),
                ("Abyss socket", "#2b2b38"),
                ("Delve socket", "#8a6a3b"),
            ]
        );
        assert_eq!(serde_json::to_value(SocketColour::White).unwrap(), json!({ "name": "White socket", "fill": "#e6e6e6" }));
    }

    fn spots(sockets: &Sockets) -> Vec<(u32, u32, Option<Toward>)> {
        let Sockets::Linked { sockets, .. } = sockets else { panic!("linked sockets") };
        sockets.iter().map(|s| (s.row, s.column, s.link)).collect()
    }

    #[test]
    fn a_six_link_zigzags_down_a_two_wide_item() {
        let chest = linked(&[&["R", "R", "G", "G", "B", "W"]]);
        use Toward::*;
        assert_eq!(
            spots(&chest),
            [(0, 0, None), (0, 1, Some(Left)), (1, 1, Some(Up)), (1, 0, Some(Right)), (2, 0, Some(Up)), (2, 1, Some(Left))]
        );
        assert_eq!(chest.summary(), "6 sockets · 6-link");
    }

    #[test]
    fn a_socket_after_a_broken_link_sits_in_its_place_unlinked() {
        let boots = linked(&[&["W", "W"], &["W"]]);
        assert_eq!(spots(&boots), [(0, 0, None), (0, 1, Some(Toward::Left)), (1, 1, None)]);
        assert_eq!(boots.summary(), "3 sockets · 2-link");
    }

    #[test]
    fn a_one_wide_item_stacks_its_sockets() {
        let wand =
            json!({ "w": 1, "sockets": [{ "group": 0, "sColour": "B" }, { "group": 0, "sColour": "B" }, { "group": 1, "sColour": "G" }] });
        let sockets = Sockets::parse(&wand, Game::Poe1);
        assert_eq!(spots(&sockets), [(0, 0, None), (1, 0, Some(Toward::Up)), (2, 0, None)]);
        let Sockets::Linked { columns, .. } = sockets else { unreachable!() };
        assert_eq!(columns, 1);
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

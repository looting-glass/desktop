//! Which items a trade stat is for. The trade site lists some stats twice under the same text and
//! tells them apart by a label after it: "+# to Armour (Local)" for the item's own Armour,
//! "+#% Chance to Block (Shields)" for shields only, "# Charm Slot (Global)" for everything but a
//! belt, whose own charm slots are the unlabelled "# Charm Slot". The game writes none of these
//! labels, so an item's mod is matched by the text without it, and the item picks the stat.

use crate::item::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatScope {
    /// Unlabelled: whatever item the mod is on, unless one of its twins is for that item.
    Any,
    /// " (Local)": the item's own properties.
    Local,
    /// " (Global)": the character, for the mods of the same text that would be local.
    Global,
    /// The items of these classes, as a label names them: "(Shields)", "(Flask)".
    Classes(&'static [&'static str]),
}

/// The labels that name which items a stat is for, and the item classes each means. Others, such
/// as "(Legacy)" for a stat that's been replaced, or "(Tier 14+)" in "Elder Guardian Map
/// (Tier 14+)", are part of the text.
const CLASS_LABELS: &[(&str, &[&str])] = &[
    ("Shields", &["Shields"]),
    ("Staves", &["Staves"]),
    ("Maps", &["Maps"]),
    ("Jewel", &["Jewels", "Abyss Jewels"]),
    ("Charm", &["Charms"]),
    ("Flask", &["Life Flasks", "Mana Flasks", "Hybrid Flasks", "Utility Flasks"]),
];

impl StatScope {
    /// A trade stat's text without its label, and the scope the label gives it.
    pub fn split(text: &str) -> (&str, StatScope) {
        let labelled = |label: &str| text.strip_suffix(')')?.strip_suffix(label)?.strip_suffix(" (");
        if let Some(text) = labelled("Local") {
            return (text, StatScope::Local);
        }
        if let Some(text) = labelled("Global") {
            return (text, StatScope::Global);
        }
        CLASS_LABELS
            .iter()
            .find_map(|&(label, classes)| Some((labelled(label)?, StatScope::Classes(classes))))
            .unwrap_or((text, StatScope::Any))
    }

    /// Whether the stat is meant for `item`, more than an unlabelled one is.
    fn is_for(self, item: &Item) -> bool {
        match self {
            StatScope::Any => false,
            StatScope::Local => has_own_stats(item),
            StatScope::Global => !has_own_stats(item),
            StatScope::Classes(classes) => classes.contains(&item.class.as_str()),
        }
    }
}

/// The stat `item` searches among those listed under one text: the one meant for it, else the
/// unlabelled one, else the first.
pub fn stat_for<'d>(ids: &'d [(String, StatScope)], item: &Item) -> &'d str {
    let id = ids.iter().find(|(_, scope)| scope.is_for(item)).or_else(|| ids.iter().find(|(_, scope)| *scope == StatScope::Any));
    &id.unwrap_or(&ids[0]).0
}

/// Whether local mods count on `item`'s own properties: its defences or weapon damage, or a
/// belt's charm slots.
fn has_own_stats(item: &Item) -> bool {
    item.has_local_props || item.class == "Belts"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_split_off_the_text() {
        assert_eq!(StatScope::split("+# to Armour (Local)"), ("+# to Armour", StatScope::Local));
        assert_eq!(StatScope::split("# Charm Slot (Global)"), ("# Charm Slot", StatScope::Global));
        assert_eq!(StatScope::split("+#% Chance to Block (Shields)"), ("+#% Chance to Block", StatScope::Classes(&["Shields"])));
        assert_eq!(StatScope::split("#% increased Duration (Flask)").1, StatScope::Classes(CLASS_LABELS[5].1));
    }

    #[test]
    fn brackets_that_name_no_items_are_part_of_the_text() {
        for text in [
            "#% Chance to Block Spell Damage (Legacy)",
            "Final Map Boss in each Map has +#% chance to drop an Elder Guardian Map (Tier 14+)",
            "# to maximum Life",
            "(Local)",
        ] {
            assert_eq!(StatScope::split(text), (text, StatScope::Any), "{text}");
        }
    }

    fn item(class: &str, has_local_props: bool) -> Item {
        Item { class: class.into(), has_local_props, ..Item::default() }
    }

    fn ids(scopes: &[StatScope]) -> Vec<(String, StatScope)> {
        scopes.iter().enumerate().map(|(i, &scope)| (format!("stat_{i}"), scope)).collect()
    }

    #[test]
    fn a_local_stat_is_for_items_with_properties_of_their_own() {
        let armour = ids(&[StatScope::Any, StatScope::Local]);
        assert_eq!(stat_for(&armour, &item("Body Armours", true)), "stat_1");
        assert_eq!(stat_for(&armour, &item("Rings", false)), "stat_0");
    }

    #[test]
    fn a_belts_charm_slots_are_its_own_and_anything_elses_global() {
        let charm_slot = ids(&[StatScope::Any, StatScope::Global]);
        assert_eq!(stat_for(&charm_slot, &item("Belts", false)), "stat_0");
        assert_eq!(stat_for(&charm_slot, &item("Coin", false)), "stat_1");
    }

    #[test]
    fn a_stat_labelled_with_classes_is_for_those_only() {
        let block = ids(&[StatScope::Classes(&["Shields"]), StatScope::Any]);
        assert_eq!(stat_for(&block, &item("Shields", true)), "stat_0");
        assert_eq!(stat_for(&block, &item("Staves", true)), "stat_1");
        let shield_only = ids(&[StatScope::Classes(&["Shields"])]);
        assert_eq!(stat_for(&shield_only, &item("Shields", true)), "stat_0");
    }
}

//! The bounds a filter starts with, spread around the item's own value, and Widen: the same
//! spread at twice the player's tolerance, for when a search finds too few listings.

use super::Filter;
use super::bounds::Bounds;

/// What a filter's bounds are spread around, so Widen can spread them again further. Filters
/// without one (item level, links, a map's tier, yes/no filters) are counts or exact, and stay as
/// they are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spread {
    /// A mod's or a total's roll, searched the player's tolerance either side; with "minimum from
    /// tier", from the bottom of the mod's tier instead. Uncapped (`trade.min_only`), it has
    /// no max, so better rolls are found too.
    Roll { value: f64, tier_min: Option<f64>, capped: bool },
    /// A measured property (a defence, a weapon's damage, speed or critical chance, a waystone's
    /// bonus), searched at least the item's own value.
    Measure(f64),
}

impl Spread {
    /// The bounds a check starts with, at the player's `tolerance` (percent).
    pub(super) fn bounds(self, tolerance: u32) -> Bounds {
        match self {
            Spread::Roll { value, tier_min, capped } => {
                let rolled = roll_span(value, tolerance, capped);
                Bounds { min: tier_min.or(rolled.min), ..rolled }
            }
            Spread::Measure(value) => Bounds::at_least(value),
        }
    }

    /// The bounds Widen searches: twice `tolerance` either side of a roll, and as far below a
    /// measured property. A tier's bottom stays the min where it's lower still.
    pub(super) fn widened(self, tolerance: u32) -> Bounds {
        let wider = widened_tolerance(tolerance);
        match self {
            Spread::Roll { value, tier_min, capped } => {
                let rolled = roll_span(value, wider, capped);
                let min = match (tier_min, rolled.min) {
                    (Some(tier), Some(min)) => Some(tier.min(min)),
                    (tier, min) => tier.or(min),
                };
                Bounds { min, ..rolled }
            }
            Spread::Measure(value) => Bounds::at_least(below(value, wider)),
        }
    }
}

/// The tolerance Widen spreads at: twice the player's, so 20% becomes 40%. Saturating, as the
/// setting comes from a config file anyone can edit.
pub fn widened_tolerance(tolerance: u32) -> u32 {
    tolerance.saturating_mul(2)
}

impl Filter {
    /// Spread the filter's bounds to Widen's, at the player's `tolerance`.
    pub fn widen(&mut self, tolerance: u32) {
        if let Some(spread) = self.spread {
            self.move_bounds(spread.bounds(tolerance), spread.widened(tolerance));
        }
    }

    /// Back from Widen's bounds to the ones the check started with.
    pub fn narrow(&mut self, tolerance: u32) {
        if let Some(spread) = self.spread {
            self.move_bounds(spread.widened(tolerance), spread.bounds(tolerance));
        }
    }

    /// Each bound still at `from` moves to `to`. One the player typed is theirs, and stays.
    fn move_bounds(&mut self, from: Bounds, to: Bounds) {
        if self.min == from.min {
            self.min = to.min;
        }
        if self.max == from.max {
            self.max = to.max;
        }
    }
}

/// The range a stat filter searches around a rolled `value`: `tolerance` percent either side,
/// widened to whole numbers (74 at 10% is 66–82), and never across zero. A negative value, a
/// "reduced" mod counted against its "increased" stat, is spanned the same way below zero (-74
/// is -82 to -66). Open for zero, which has nothing to bound yet, though its row still offers both.
pub(super) fn span(value: f64, tolerance: u32) -> Bounds {
    if value < 0.0 {
        let mirrored = span(-value, tolerance);
        return Bounds::between(mirrored.max.map(|max| -max), mirrored.min.map(|min| -min));
    }
    if value == 0.0 {
        return Bounds::between(None, None);
    }
    // Divided last, so whole percentages of whole rolls come out exact: 50 * 1.1 is
    // 55.000000000000007 and would round up to 56.
    let percent = |p: f64| value * p / 100.0;
    let t = tolerance as f64;
    Bounds::between(Some(percent(100.0 - t).floor().max(0.0)), Some(percent(100.0 + t).ceil()))
}

/// `span` for a roll, whose max is left open when it isn't `capped`.
fn roll_span(value: f64, tolerance: u32, capped: bool) -> Bounds {
    let spanned = span(value, tolerance);
    Bounds { max: if capped { spanned.max } else { None }, ..spanned }
}

/// `value` less `tolerance` percent, rounded down to the precision the value has: whole numbers
/// for armour (1,043 at 40% is 625), hundredths for attack speed (1.5 at 40% is 0.9). Never below
/// zero.
fn below(value: f64, tolerance: u32) -> f64 {
    let scale = if value.fract() == 0.0 { 1.0 } else { 100.0 };
    // In whole units of that precision, so the product is exact before it's rounded down.
    let units = (value * scale).round();
    (units * (100.0 - tolerance as f64) / 100.0).floor().max(0.0) / scale
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade::Comparison;

    #[test]
    fn span_is_the_roll_give_or_take_the_tolerance_in_whole_numbers() {
        assert_eq!(span(74.0, 10), Bounds::between(Some(66.0), Some(82.0)));
        assert_eq!(span(5.0, 10), Bounds::between(Some(4.0), Some(6.0)), "small rolls still get a span");
        assert_eq!(span(50.0, 10), Bounds::between(Some(45.0), Some(55.0)), "exact products stay exact");
        assert_eq!(span(100.0, 10), Bounds::between(Some(90.0), Some(110.0)));
        assert_eq!(span(90.0, 30), Bounds::between(Some(63.0), Some(117.0)));
        assert_eq!(span(52.0, 0), Bounds::between(Some(52.0), Some(52.0)), "no tolerance: the exact roll");
        assert_eq!(span(0.0, 10), Bounds::between(None, None), "a roll of 0: nothing to bound yet, but still a roll");
        assert_eq!(span(-12.0, 10), Bounds::between(Some(-14.0), Some(-10.0)), "a reduced roll, below zero");
        assert_eq!(span(-10.0, 150), Bounds::between(Some(-25.0), Some(0.0)), "stops at zero from below too");
        assert_eq!(span(10.0, 150), Bounds::between(Some(0.0), Some(25.0)), "a tolerance over 100% stops at zero");
    }

    #[test]
    fn widening_a_roll_spans_it_at_twice_the_tolerance() {
        let life = Spread::Roll { value: 52.0, tier_min: None, capped: true };
        assert_eq!(life.bounds(20), Bounds::between(Some(41.0), Some(63.0)), "the default 20%");
        assert_eq!(life.widened(20), Bounds::between(Some(31.0), Some(73.0)), "40% either side");
        let reduced = Spread::Roll { value: -12.0, tier_min: None, capped: true };
        assert_eq!(reduced.widened(10), Bounds::between(Some(-15.0), Some(-9.0)), "below zero, as span is");
    }

    #[test]
    fn widening_keeps_the_bottom_of_a_tier_where_it_is_lower() {
        // The PoE 2 sceptre's 41% increased Spirit, tier range 39–44.
        let spirit = Spread::Roll { value: 41.0, tier_min: Some(39.0), capped: true };
        assert_eq!(spirit.bounds(20), Bounds::between(Some(39.0), Some(50.0)), "minimum from tier");
        assert_eq!(spirit.widened(20), Bounds::between(Some(24.0), Some(58.0)), "40% below is lower than the tier");
        let narrow = Spread::Roll { value: 41.0, tier_min: Some(20.0), capped: true };
        assert_eq!(narrow.widened(20).min, Some(20.0), "a tier reaching further down keeps its bottom");
    }

    #[test]
    fn an_uncapped_roll_has_no_max_before_or_after_widen() {
        let life = Spread::Roll { value: 52.0, tier_min: None, capped: false };
        assert_eq!(life.bounds(20), Bounds::between(Some(41.0), None), "at least 20% less, a max left to type");
        assert_eq!(life.widened(20), Bounds::between(Some(31.0), None));
        let spirit = Spread::Roll { value: 41.0, tier_min: Some(39.0), capped: false };
        assert_eq!(spirit.bounds(20), Bounds::between(Some(39.0), None), "minimum from tier still sets the min");
    }

    #[test]
    fn widen_doubles_the_tolerance_however_large_the_config_makes_it() {
        assert_eq!(widened_tolerance(20), 40);
        assert_eq!(widened_tolerance(0), 0);
        assert_eq!(widened_tolerance(u32::MAX), u32::MAX, "no overflow from a hand-edited config");
        assert_eq!(Spread::Roll { value: 52.0, tier_min: None, capped: true }.widened(u32::MAX).min, Some(0.0), "never across zero");
    }

    #[test]
    fn widening_a_measured_property_searches_twice_the_tolerance_below_it() {
        let armour = Spread::Measure(1043.0);
        assert_eq!(armour.bounds(20), Bounds::at_least(1043.0), "the item's own value to start");
        assert_eq!(armour.widened(20), Bounds::at_least(625.0), "40% less, in whole numbers");
        assert_eq!(Spread::Measure(1.5).widened(20), Bounds::at_least(0.9), "attack speed keeps its hundredths");
        assert_eq!(Spread::Measure(7.35).widened(10), Bounds::at_least(5.88));
        assert_eq!(Spread::Measure(300.0).widened(60), Bounds::at_least(0.0), "never below zero");
    }

    fn life_filter(min: Option<f64>, max: Option<f64>) -> Filter {
        Filter {
            id: "explicit.stat_3299347043".into(),
            label: "+52 to maximum Life".into(),
            tag: "explicit".into(),
            enabled: false,
            min,
            max,
            tier: None,
            range: None,
            roll: Some("52".into()),
            comparison: Comparison::Range,
            spread: Some(Spread::Roll { value: 52.0, tier_min: None, capped: true }),
        }
    }

    #[test]
    fn widen_and_narrow_move_the_bounds_the_check_filled_in() {
        let mut life = life_filter(Some(41.0), Some(63.0));
        life.widen(20);
        assert_eq!((life.min, life.max), (Some(31.0), Some(73.0)));
        life.narrow(20);
        assert_eq!((life.min, life.max), (Some(41.0), Some(63.0)), "back where it started");
    }

    #[test]
    fn a_bound_the_player_typed_or_cleared_stays() {
        let mut typed = life_filter(Some(50.0), Some(63.0));
        typed.widen(20);
        assert_eq!((typed.min, typed.max), (Some(50.0), Some(73.0)), "the typed min stays");
        let mut cleared = life_filter(Some(41.0), None);
        cleared.widen(20);
        cleared.narrow(20);
        assert_eq!((cleared.min, cleared.max), (Some(41.0), None), "no max stays no max");
    }

    #[test]
    fn a_filter_with_nothing_to_spread_stays_as_it_is() {
        let mut links = Filter { spread: None, comparison: Comparison::AtLeast, ..life_filter(Some(6.0), None) };
        links.widen(20);
        assert_eq!((links.min, links.max), (Some(6.0), None));
    }
}

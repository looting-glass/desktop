//! Amounts as the windows show them.

/// An amount with fewer decimals the bigger it is, never in exponent form: 1820, 18.2, 1.82,
/// 0.09. Two decimals at most, which is as fine as a trade gets.
pub fn short(v: f64) -> String {
    if v >= 100.0 {
        format!("{v:.0}")
    } else if v >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// `v` rounded to `digits` significant figures, the way people round a price: 12.37 → 12 and
/// 1234 → 1200 with two.
pub fn significant(v: f64, digits: i32) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    // Decimals to keep; negative ones round to tens, hundreds, …
    let decimals = digits - 1 - v.abs().log10().floor() as i32;
    // Scaling by a whole power of ten each way keeps 1234 → 1200 exact (0.01 isn't).
    if decimals >= 0 {
        let scale = 10f64.powi(decimals);
        (v * scale).round() / scale
    } else {
        let scale = 10f64.powi(-decimals);
        (v / scale).round() * scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_significant_figures() {
        assert_eq!(significant(4.0, 2), 4.0);
        assert_eq!(significant(12.37, 2), 12.0);
        assert_eq!(significant(1.53, 2), 1.5);
        assert_eq!(significant(0.844, 2), 0.84);
        assert_eq!(significant(1234.0, 2), 1200.0);
        assert_eq!(significant(0.0, 2), 0.0);
    }

    #[test]
    fn fewer_decimals_for_bigger_amounts() {
        assert_eq!(short(1820.4), "1820");
        assert_eq!(short(100.0), "100");
        assert_eq!(short(18.24), "18.2");
        assert_eq!(short(1.824), "1.82");
        assert_eq!(short(0.0898), "0.09");
    }
}

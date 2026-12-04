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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fewer_decimals_for_bigger_amounts() {
        assert_eq!(short(1820.4), "1820");
        assert_eq!(short(100.0), "100");
        assert_eq!(short(18.24), "18.2");
        assert_eq!(short(1.824), "1.82");
        assert_eq!(short(0.0898), "0.09");
    }
}

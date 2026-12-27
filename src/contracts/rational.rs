// SPDX-License-Identifier: MIT OR Apache-2.0
//! Media timestamps (spec.txt §7.5 rule 6, §7.15.4).
//!
//! PTS, DTS and duration are rational values in an explicit timebase. They are
//! never stored as `f32`. Conversion to a presentation clock happens only at the
//! presentation boundary, through [`Rational::rescale`].

/// A rational timestamp: `num / den` seconds, with `den > 0`.
#[derive(Clone, Copy, Debug)]
pub struct Rational {
    num: i64,
    den: i64,
}

impl Rational {
    /// Builds `num / den`. Returns `None` when `den` is zero.
    ///
    /// A negative denominator is folded into the numerator, so `den` is always
    /// positive in a stored value.
    pub fn new(num: i64, den: i64) -> Option<Rational> {
        if den == 0 {
            return None;
        }
        let (num, den) = if den < 0 {
            (num.checked_neg()?, den.checked_neg()?)
        } else {
            (num, den)
        };
        Some(Rational { num, den })
    }

    /// The numerator.
    pub fn num(self) -> i64 {
        self.num
    }

    /// The denominator. Always positive.
    pub fn den(self) -> i64 {
        self.den
    }

    /// Expresses this timestamp as integer ticks of `timebase`, rounding halves
    /// away from zero. Returns `None` on overflow or a zero timebase numerator.
    ///
    /// `timebase` gives seconds per tick, so the tick count is
    /// `self / timebase = (num * timebase.den) / (den * timebase.num)`.
    pub fn rescale(self, timebase: Rational) -> Option<i64> {
        if timebase.num == 0 {
            return None;
        }
        // Work in i128 so the intermediate products cannot overflow i64.
        let mut num = (self.num as i128) * (timebase.den as i128);
        let mut den = (self.den as i128) * (timebase.num as i128);
        if den < 0 {
            num = -num;
            den = -den;
        }
        let half = den / 2;
        let rounded = if num >= 0 {
            (num + half) / den
        } else {
            -((-num + half) / den)
        };
        i64::try_from(rounded).ok()
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        // Cross-multiplication, so 1/2 == 2/4. Both denominators are positive.
        (self.num as i128) * (other.den as i128) == (other.num as i128) * (self.den as i128)
    }
}

impl Eq for Rational {}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(num: i64, den: i64) -> Rational {
        Rational::new(num, den).expect("valid rational")
    }

    #[test]
    fn zero_denominator_is_rejected() {
        assert!(Rational::new(1, 0).is_none());
    }

    #[test]
    fn negative_denominator_is_normalised() {
        let v = r(1, -2);
        assert_eq!(v.num(), -1);
        assert_eq!(v.den(), 2);
    }

    #[test]
    fn equality_is_by_value_not_representation() {
        assert_eq!(r(1, 2), r(2, 4));
        assert_ne!(r(1, 3), r(1, 2));
    }

    #[test]
    fn rescale_between_common_timebases_is_exact() {
        let ninety_khz = r(1, 90_000);
        let ms = r(1, 1000);
        // 3000 ticks at 90 kHz is 1/30 s, which is 33.33 ms, rounding to 33.
        assert_eq!(r(3000, 90_000).rescale(ms), Some(33));
        // 1 second in 90 kHz ticks.
        assert_eq!(r(1, 1).rescale(ninety_khz), Some(90_000));
    }

    #[test]
    fn rescale_rounds_halves_away_from_zero() {
        let sec = r(1, 1);
        let ms = r(1, 1000);
        // 0.0025 s = 2.5 ms rounds to 3; -0.0025 s rounds to -3.
        assert_eq!(r(25, 10_000).rescale(ms), Some(3));
        assert_eq!(r(-25, 10_000).rescale(ms), Some(-3));
        assert_eq!(r(1, 2).rescale(sec), Some(1));
        assert_eq!(r(-1, 2).rescale(sec), Some(-1));
    }

    #[test]
    fn rescale_rejects_zero_timebase() {
        assert_eq!(r(1, 2).rescale(Rational { num: 0, den: 1 }), None);
    }

    #[test]
    fn rescale_uses_wide_intermediates_and_reports_overflow() {
        let ns = r(1, 1_000_000_000);
        // 10 hours of 90 kHz ticks is 3.24e9 ticks, i.e. 3.6e13 ns: fits in i64.
        assert_eq!(
            r(10 * 3600 * 90_000, 90_000).rescale(ns),
            Some(36_000_000_000_000)
        );
        // i64::MAX / 4 ticks at 90 kHz is about 2.6e22 ns: does not fit in i64.
        assert_eq!(r(i64::MAX / 4, 90_000).rescale(ns), None);
    }
}

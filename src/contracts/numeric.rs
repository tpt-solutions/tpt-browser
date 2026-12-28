// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numeric contract (spec.txt §7.5).
//!
//! Every conversion between the numeric regimes lives in this module. No other
//! code may invent its own rounding. Halves round away from zero everywhere.

/// CSS computed value. `f32`, canonical computed unit.
pub type CssNum = f32;

/// Layout geometry: `i32` in units of 1/64 px.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Px(i32);

/// Text metrics: 16.16 fixed point (`i32` raw, 1/65536 units).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fx(i32);

/// Number of raw `Px` units per whole pixel.
pub const PX_UNITS_PER_PX: i32 = 64;
/// Number of raw `Fx` units per whole pixel (16 fractional bits).
pub const FX_ONE: i32 = 1 << 16;
/// `Fx` raw units per one `Px` raw unit (1/65536 vs 1/64 is a factor of 1024).
const FX_PER_PX_UNIT: i64 = (FX_ONE / PX_UNITS_PER_PX) as i64;

impl Px {
    pub const ZERO: Px = Px(0);

    /// Builds a `Px` from its raw 1/64 px representation.
    pub const fn from_raw(raw: i32) -> Px {
        Px(raw)
    }

    /// The raw 1/64 px representation.
    pub const fn raw(self) -> i32 {
        self.0
    }
}

impl Fx {
    pub const ZERO: Fx = Fx(0);

    /// Builds an `Fx` from its raw 16.16 representation.
    pub const fn from_raw(raw: i32) -> Fx {
        Fx(raw)
    }

    /// The raw 16.16 representation.
    pub const fn raw(self) -> i32 {
        self.0
    }
}

/// Divides `num` by `den` (`den > 0`), rounding halves away from zero.
fn div_round_half_away(num: i64, den: i64) -> i64 {
    debug_assert!(den > 0);
    let half = den / 2;
    if num >= 0 {
        (num + half) / den
    } else {
        -((-num + half) / den)
    }
}

/// `Fx -> Px`: round to the nearest 1/64 px; halves away from zero.
pub fn fx_to_px(fx: Fx) -> Px {
    // Rounding is done on the raw value in one integer step, so no f32 is used.
    let raw = div_round_half_away(fx.0 as i64, FX_PER_PX_UNIT);
    // A 16.16 value is at most 2^31 raw, so the quotient is at most 2^21.
    Px(raw as i32)
}

/// `Px -> Fx`: exact shift. Returns `None` when the value does not fit in
/// 16.16, i.e. when `|px| >= 32768 px` (`|raw| >= 2^21`), so no silent
/// overflow occurs.
pub fn px_to_fx(px: Px) -> Option<Fx> {
    let shifted = (px.0 as i64) * FX_PER_PX_UNIT;
    i32::try_from(shifted).ok().map(Fx)
}

/// `Px -> f32`: the value in CSS pixels. Exact for `|raw| <= 2^24`, the range
/// over which every raw value is representable in `f32`.
pub fn px_to_f32(px: Px) -> f32 {
    px.0 as f32 / PX_UNITS_PER_PX as f32
}

/// `f32 -> Px`: saturating; halves away from zero. NaN maps to zero.
pub fn f32_to_px(value: f32) -> Px {
    // `f32::round` rounds halves away from zero. `as` saturates at the i32
    // bounds and maps NaN to 0.
    Px(libm::roundf(value * PX_UNITS_PER_PX as f32) as i32)
}

/// `f32 -> u8`: the single rounding path for colour channels (spec §7.5 rule 4).
///
/// Clamps to `[0, 255]`, then rounds halves away from zero. NaN maps to 0.
/// In the full workspace this function is owned by `tpt-raster`.
pub fn round_to_u8(value: f32) -> u8 {
    let clamped = if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 255.0)
    };
    libm::roundf(clamped) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_to_px_rounds_halves_away_from_zero() {
        // 1/128 px is exactly half of one 1/64 px step.
        assert_eq!(fx_to_px(Fx::from_raw(512)), Px::from_raw(1));
        assert_eq!(fx_to_px(Fx::from_raw(-512)), Px::from_raw(-1));
        assert_eq!(fx_to_px(Fx::from_raw(511)), Px::from_raw(0));
        assert_eq!(fx_to_px(Fx::from_raw(-511)), Px::from_raw(0));
        assert_eq!(fx_to_px(Fx::from_raw(1024)), Px::from_raw(1));
    }

    #[test]
    fn fx_to_px_loss_is_at_most_half_a_unit() {
        // Documented loss bound: |Fx->Px->Fx - original| <= 1/128 px (512 raw Fx).
        for raw in (-200_000..200_000).step_by(37) {
            let fx = Fx::from_raw(raw);
            let back = px_to_fx(fx_to_px(fx)).expect("small values fit");
            assert!(
                (back.raw() - raw).abs() <= 512,
                "raw {raw} -> {}",
                back.raw()
            );
        }
    }

    #[test]
    fn px_to_fx_round_trip_is_exact() {
        for raw in (-1_000_000..1_000_000).step_by(997) {
            let px = Px::from_raw(raw);
            let fx = px_to_fx(px).expect("fits");
            assert_eq!(fx_to_px(fx), px);
        }
    }

    #[test]
    fn px_to_fx_rejects_overflow_instead_of_wrapping() {
        assert!(px_to_fx(Px::from_raw(i32::MAX)).is_none());
        assert!(px_to_fx(Px::from_raw(i32::MIN)).is_none());
        // 2^21 raw Px units is exactly 32768 px, one past the 16.16 range.
        assert!(px_to_fx(Px::from_raw(1 << 21)).is_none());
        assert!(px_to_fx(Px::from_raw((1 << 21) - 1)).is_some());
    }

    #[test]
    fn px_to_f32_is_exact_within_f32_integer_range() {
        for raw in [-(1 << 24), -4097, -1, 0, 1, 63, 64, 4097, 1 << 24] {
            let px = Px::from_raw(raw);
            let f = px_to_f32(px);
            assert_eq!(f32_to_px(f), px, "raw {raw}");
        }
    }

    #[test]
    fn f32_to_px_rounds_halves_away_from_zero_and_saturates() {
        assert_eq!(f32_to_px(0.5 / 64.0), Px::from_raw(1));
        assert_eq!(f32_to_px(-0.5 / 64.0), Px::from_raw(-1));
        assert_eq!(f32_to_px(f32::MAX), Px::from_raw(i32::MAX));
        assert_eq!(f32_to_px(f32::MIN), Px::from_raw(i32::MIN));
        assert_eq!(f32_to_px(f32::NAN), Px::ZERO);
    }

    #[test]
    fn round_to_u8_halves_away_from_zero_and_clamps() {
        assert_eq!(round_to_u8(0.5), 1);
        assert_eq!(round_to_u8(1.5), 2);
        assert_eq!(round_to_u8(2.5), 3);
        assert_eq!(round_to_u8(254.5), 255);
        assert_eq!(round_to_u8(-0.4), 0);
        assert_eq!(round_to_u8(300.0), 255);
        assert_eq!(round_to_u8(f32::NAN), 0);
    }
}

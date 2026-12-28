// SPDX-License-Identifier: MIT OR Apache-2.0
//! Media clock and A/V drift measurement (spec.txt §7.15.5).
//!
//! Audio is the default master clock when it is present. PTS values stay
//! rational. They are converted to the presentation clock only here, at the
//! presentation boundary, through `Rational::rescale`. Drift between clock
//! domains is measured and reported. It is never allowed to accumulate silently
//! (§7.15.5 rule 7).

use super::rational::Rational;

/// Nanoseconds per second, as a timebase: one tick is one nanosecond.
const NANOSECOND_TIMEBASE: (i64, i64) = (1, 1_000_000_000);

/// Converts a rational PTS to nanoseconds of presentation time, rounding halves
/// away from zero. Returns `None` on overflow.
pub fn presentation_ns(pts: Rational) -> Option<i64> {
    let (num, den) = NANOSECOND_TIMEBASE;
    let timebase = Rational::new(num, den)?;
    pts.rescale(timebase)
}

/// One drift observation between the audio and video clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftSample {
    /// Signed drift in nanoseconds: positive when video is behind audio.
    pub drift_ns: i64,
    /// Whether `|drift_ns|` exceeds the meter's threshold.
    pub exceeded: bool,
}

/// Accumulates drift observations for one playback session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftMeter {
    threshold_ns: i64,
    observations: u64,
    exceeded_count: u64,
    max_abs_ns: i64,
}

impl DriftMeter {
    /// A meter that flags any drift larger than `threshold_ns` in absolute value.
    pub fn new(threshold_ns: i64) -> Self {
        Self {
            threshold_ns: threshold_ns.abs(),
            observations: 0,
            exceeded_count: 0,
            max_abs_ns: 0,
        }
    }

    /// Records the audio and video PTS being presented at the same instant.
    /// Returns `None` if a conversion or the subtraction overflows. Nothing is
    /// recorded in that case, so the overflow is visible to the caller.
    pub fn observe(&mut self, audio_pts: Rational, video_pts: Rational) -> Option<DriftSample> {
        let audio = presentation_ns(audio_pts)?;
        let video = presentation_ns(video_pts)?;
        let drift_ns = video.checked_sub(audio)?;
        let abs = drift_ns.checked_abs()?;
        let exceeded = abs > self.threshold_ns;

        self.observations += 1;
        if exceeded {
            self.exceeded_count += 1;
        }
        self.max_abs_ns = self.max_abs_ns.max(abs);
        Some(DriftSample { drift_ns, exceeded })
    }

    /// Number of observations recorded.
    pub fn observations(&self) -> u64 {
        self.observations
    }

    /// Number of observations that exceeded the threshold.
    pub fn exceeded_count(&self) -> u64 {
        self.exceeded_count
    }

    /// Largest absolute drift seen, in nanoseconds.
    pub fn max_abs_ns(&self) -> i64 {
        self.max_abs_ns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_timebases_at_the_same_instant_have_no_drift() {
        // One second of audio at 48 kHz and one second of video at 30000/1000 timebase.
        let audio = Rational::new(48_000, 48_000).expect("valid");
        let video = Rational::new(1000, 1000).expect("valid");
        let mut meter = DriftMeter::new(1_000_000);
        let sample = meter.observe(audio, video).expect("no overflow");
        assert_eq!(sample.drift_ns, 0);
        assert!(!sample.exceeded);
    }

    #[test]
    fn drift_over_threshold_is_counted_and_reported() {
        let audio = Rational::new(1, 1).expect("valid"); // 1.000 s
        let video = Rational::new(1_001_000_000, 1_000_000_000).expect("valid"); // 1.001 s
        let mut meter = DriftMeter::new(500_000); // 0.5 ms
        let sample = meter.observe(audio, video).expect("no overflow");
        assert_eq!(sample.drift_ns, 1_000_000);
        assert!(sample.exceeded);
        assert_eq!(meter.exceeded_count(), 1);
        assert_eq!(meter.max_abs_ns(), 1_000_000);
    }

    #[test]
    fn negative_drift_counts_by_absolute_value() {
        let audio = Rational::new(2, 1).expect("valid");
        let video = Rational::new(1, 1).expect("valid"); // video one second behind
        let mut meter = DriftMeter::new(1);
        let sample = meter.observe(audio, video).expect("no overflow");
        assert_eq!(sample.drift_ns, -1_000_000_000);
        assert!(sample.exceeded);
        assert_eq!(meter.max_abs_ns(), 1_000_000_000);
    }

    #[test]
    fn max_drift_is_kept_even_after_it_recovers() {
        let mut meter = DriftMeter::new(10);
        let one = Rational::new(1, 1).expect("valid");
        let late = Rational::new(1_000_100, 1_000_000).expect("valid");
        meter.observe(one, late);
        meter.observe(one, one);
        assert_eq!(meter.observations(), 2);
        assert_eq!(meter.max_abs_ns(), 100_000);
    }

    #[test]
    fn overflowing_conversion_records_nothing() {
        let huge = Rational::new(i64::MAX, 1).expect("valid");
        let mut meter = DriftMeter::new(0);
        assert_eq!(meter.observe(huge, huge), None);
        assert_eq!(meter.observations(), 0);
    }
}

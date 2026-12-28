// SPDX-License-Identifier: MIT OR Apache-2.0
//! Video colour metadata (spec.txt §7.15.12).
//!
//! Colour metadata is explicit. Nothing is guessed from resolution or container.
//! `Unspecified` is a real value, and a decoder reports it rather than picking
//! BT.709 for the caller. YCbCr to RGB conversion and tone mapping are done by
//! `tpt-colour`, not here.

/// Colour primaries (ITU-T H.273 names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPrimaries {
    Bt709,
    Bt601_525,
    Bt601_625,
    Bt2020,
    /// DCI-P3 with the D65 white point (Display P3).
    DisplayP3,
    Unspecified,
}

/// Transfer characteristics (ITU-T H.273 names, plus sRGB).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferCharacteristics {
    Bt709,
    Srgb,
    Linear,
    /// SMPTE ST 2084 (PQ).
    Pq,
    /// ARIB STD-B67 (HLG).
    Hlg,
    Unspecified,
}

/// YCbCr matrix coefficients.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MatrixCoefficients {
    /// RGB, no matrix.
    Identity,
    Bt601,
    Bt709,
    Bt2020Ncl,
    Unspecified,
}

/// Quantisation range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorRange {
    Limited,
    Full,
    Unspecified,
}

/// SMPTE mastering display metadata. Chromaticities are CIE 1931 xy pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MasteringMetadata {
    /// Red, green, blue primaries as `[x, y]`.
    pub primaries: [[f32; 2]; 3],
    pub white_point: [f32; 2],
    /// Luminance in cd/m^2.
    pub min_luminance: f32,
    pub max_luminance: f32,
}

/// Content light level metadata, in cd/m^2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentLightMetadata {
    pub max_cll: u16,
    pub max_fall: u16,
}

/// Colour metadata carried by every video frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoColorMetadata {
    pub primaries: ColorPrimaries,
    pub transfer: TransferCharacteristics,
    pub matrix: MatrixCoefficients,
    pub range: ColorRange,
    pub mastering: Option<MasteringMetadata>,
    pub content_light: Option<ContentLightMetadata>,
}

impl VideoColorMetadata {
    /// Metadata with every field unspecified. A decoder that cannot read the
    /// stream's colour signalling starts from this, not from a guess.
    pub const UNSPECIFIED: VideoColorMetadata = VideoColorMetadata {
        primaries: ColorPrimaries::Unspecified,
        transfer: TransferCharacteristics::Unspecified,
        matrix: MatrixCoefficients::Unspecified,
        range: ColorRange::Unspecified,
        mastering: None,
        content_light: None,
    };

    /// Whether the transfer is an HDR transfer (PQ or HLG). An HDR-to-SDR output
    /// path needs tone mapping (§7.15.12 rule 3).
    pub fn is_hdr(&self) -> bool {
        matches!(
            self.transfer,
            TransferCharacteristics::Pq | TransferCharacteristics::Hlg
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unspecified_is_not_guessed_as_bt709() {
        let m = VideoColorMetadata::UNSPECIFIED;
        assert_eq!(m.primaries, ColorPrimaries::Unspecified);
        assert_eq!(m.matrix, MatrixCoefficients::Unspecified);
        assert!(!m.is_hdr());
    }

    #[test]
    fn pq_and_hlg_are_hdr() {
        let mut m = VideoColorMetadata::UNSPECIFIED;
        m.transfer = TransferCharacteristics::Pq;
        assert!(m.is_hdr());
        m.transfer = TransferCharacteristics::Hlg;
        assert!(m.is_hdr());
        m.transfer = TransferCharacteristics::Srgb;
        assert!(!m.is_hdr());
    }
}

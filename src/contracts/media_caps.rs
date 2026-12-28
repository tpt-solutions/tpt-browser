// SPDX-License-Identifier: MIT OR Apache-2.0
//! Media capability matrix (spec.txt §7.15.2, §7.15.3).
//!
//! Every media implementation reports a matrix. The reports must be truthful:
//! a container being recognised is not support, and a flag is set only when
//! its verification exists. This module defines the matrix type. It does not
//! ship a default matrix, because a default would claim verification that has
//! not been done (`tpt-kinetix` checks are Phase 0 work, TODO §0.8).

use alloc::vec::Vec;

use super::media::{ChannelLayout, PixelFormat, SampleFormat};

/// Container formats named in the spec's codec policy table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Container {
    WebM,
    Matroska,
    Mp4,
    /// Fragmented MP4 and CMAF.
    Fmp4Cmaf,
    Ogg,
    Wav,
    Aiff,
    WebVtt,
}

/// Codecs named in the spec's codec policy table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Codec {
    Av1,
    Vp8,
    Vp9,
    Opus,
    Vorbis,
    Flac,
    Mp3,
    Pcm,
    H264,
    Aac,
    Hevc,
}

/// Whether a media query can be answered "supported" for this capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Unsupported,
    Supported,
}

/// One capability record. Flags are set only from verified results.
///
/// `hardware_accelerated` is not a field: the pure-Rust core never reports it,
/// so there is no way to set it to `true` (§7.15.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecCapability {
    pub container: Container,
    pub codec: Codec,
    pub profile: Option<u32>,
    pub level: Option<u32>,
    pub pixel_format: Option<PixelFormat>,
    pub sample_format: Option<SampleFormat>,
    pub channels: Option<ChannelLayout>,
    pub decode: bool,
    pub encode: bool,
    /// Byte-exact against the declared reference oracle.
    pub pixel_exact: bool,
    /// Same input gives same output across supported targets.
    pub deterministic: bool,
    /// Decode meets the real-time allocation, lock and panic contract (§7.15.14).
    pub real_time: bool,
    /// Licence audit passed (§7.15.3).
    pub patent_clear: bool,
    /// Exposed in the shipped browser. Requires `patent_clear`.
    pub publishable: bool,
}

/// A set of capability records for one media implementation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapabilityMatrix {
    records: Vec<CodecCapability>,
}

impl CapabilityMatrix {
    /// An empty matrix: nothing is supported.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a verified record.
    pub fn add(&mut self, capability: CodecCapability) {
        self.records.push(capability);
    }

    /// Whether `codec` in `container` can be decoded at all. A record must exist
    /// with `decode` set. Recognising the container alone is not support.
    pub fn decode_support(&self, container: Container, codec: Codec) -> Support {
        let found = self
            .records
            .iter()
            .any(|r| r.container == container && r.codec == codec && r.decode);
        if found {
            Support::Supported
        } else {
            Support::Unsupported
        }
    }

    /// Whether decode is supported and exposed in the shipped browser.
    pub fn publishable_decode(&self, container: Container, codec: Codec) -> bool {
        self.records.iter().any(|r| {
            r.container == container
                && r.codec == codec
                && r.decode
                && r.patent_clear
                && r.publishable
        })
    }

    /// All records, in the order they were added.
    pub fn records(&self) -> &[CodecCapability] {
        &self.records
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(container: Container, codec: Codec) -> CodecCapability {
        CodecCapability {
            container,
            codec,
            profile: None,
            level: None,
            pixel_format: None,
            sample_format: None,
            channels: None,
            decode: true,
            encode: false,
            pixel_exact: false,
            deterministic: false,
            real_time: false,
            patent_clear: false,
            publishable: false,
        }
    }

    #[test]
    fn recognised_container_without_a_record_is_unsupported() {
        let matrix = CapabilityMatrix::new();
        assert_eq!(
            matrix.decode_support(Container::WebM, Codec::Vp9),
            Support::Unsupported
        );
    }

    #[test]
    fn supported_decode_needs_a_matching_record() {
        let mut matrix = CapabilityMatrix::new();
        matrix.add(record(Container::Ogg, Codec::Vorbis));
        assert_eq!(
            matrix.decode_support(Container::Ogg, Codec::Vorbis),
            Support::Supported
        );
        assert_eq!(
            matrix.decode_support(Container::WebM, Codec::Vorbis),
            Support::Unsupported,
            "a record applies only to its own container"
        );
    }

    #[test]
    fn codec_without_patent_clearance_is_not_publishable_even_if_decodable() {
        let mut matrix = CapabilityMatrix::new();
        matrix.add(record(Container::Mp4, Codec::H264));
        assert!(!matrix.publishable_decode(Container::Mp4, Codec::H264));
    }

    #[test]
    fn publishable_requires_patent_clear_and_publishable_flags() {
        let mut matrix = CapabilityMatrix::new();
        let mut cap = record(Container::WebM, Codec::Opus);
        cap.patent_clear = true;
        cap.publishable = true;
        matrix.add(cap);
        assert!(matrix.publishable_decode(Container::WebM, Codec::Opus));
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! Media packet, frame and buffer types (spec.txt §7.15.4, §7.15.13).
//!
//! Timestamps are `Rational`. A timebase belongs to the stream, never to the
//! codec. Frames are immutable once published (`Arc`). Plane memory is either
//! local or a shared region named by a capability handle. A frame crosses a
//! process boundary only through a granted handle.

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::ipc::CapabilityHandle;
use super::rational::Rational;
use super::video_color::VideoColorMetadata;

/// Identifies one stream inside a container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StreamId(pub u32);

/// Width and height in samples or pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// A rectangle in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Chroma layout of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chroma {
    Mono,
    Yuv420,
    Yuv422,
    Yuv444,
}

/// Pixel format: chroma layout plus bit depth. Constructed only through
/// [`PixelFormat::new`], which accepts the depths the spec names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PixelFormat {
    chroma: Chroma,
    bit_depth: u8,
}

impl PixelFormat {
    /// Builds a format. Returns `None` for a bit depth other than 8, 10 or 12.
    pub fn new(chroma: Chroma, bit_depth: u8) -> Option<PixelFormat> {
        matches!(bit_depth, 8 | 10 | 12).then_some(PixelFormat { chroma, bit_depth })
    }

    pub fn chroma(self) -> Chroma {
        self.chroma
    }

    pub fn bit_depth(self) -> u8 {
        self.bit_depth
    }
}

/// Audio sample format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SampleFormat {
    U8,
    I16,
    I32,
    F32,
}

/// Channel layout of an audio buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelLayout {
    Mono,
    Stereo,
    Surround5_1,
    /// Any other count, named by its number of channels.
    Custom(u8),
}

/// Plane memory for one plane of a frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaneData {
    /// Bytes owned by this process.
    Local(Vec<u8>),
    /// A granted shared region, sized and revocable (spec §7.12 rule 3).
    Shared(CapabilityHandle),
}

/// One plane: its row stride and its memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plane {
    pub stride: u32,
    pub data: PlaneData,
}

/// The planes of one frame, in format order.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PlaneSet {
    pub planes: Vec<Plane>,
}

/// A compressed packet. `data` is owned bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaPacket {
    pub stream_id: StreamId,
    pub pts: Option<Rational>,
    pub dts: Option<Rational>,
    pub duration: Option<Rational>,
    pub keyframe: bool,
    pub data: Vec<u8>,
}

/// A decoded video frame. Immutable once published, so it is shared by `Arc`.
/// `PartialEq` only: the colour metadata carries `f32` values.
#[derive(Clone, Debug, PartialEq)]
pub struct VideoFrame {
    pub format: PixelFormat,
    pub coded_size: Size,
    pub visible_rect: Rect,
    pub planes: PlaneSet,
    pub color: VideoColorMetadata,
    pub pts: Rational,
    pub duration: Option<Rational>,
}

/// A decoded audio buffer. Immutable once published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioBuffer {
    pub format: SampleFormat,
    pub sample_rate: u32,
    pub channels: ChannelLayout,
    pub frames: u32,
    pub pts: Rational,
    pub duration: Option<Rational>,
}

/// A frame as it is handed between stages.
pub type SharedVideoFrame = Arc<VideoFrame>;

/// Why a decoded frame was dropped. Drops are events, not silent side effects (§7.15.4 rule 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameDropReason {
    /// Presented too late against the master clock.
    Late,
    /// Dropped to keep up with the clock.
    Overload,
    /// Discarded by a flush after a seek.
    Flush,
    /// Discarded at close.
    Close,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_format_accepts_only_spec_bit_depths() {
        assert!(PixelFormat::new(Chroma::Yuv420, 8).is_some());
        assert!(PixelFormat::new(Chroma::Yuv422, 10).is_some());
        assert!(PixelFormat::new(Chroma::Yuv444, 12).is_some());
        assert!(PixelFormat::new(Chroma::Yuv420, 9).is_none());
        assert!(PixelFormat::new(Chroma::Mono, 16).is_none());
    }

    #[test]
    fn packet_timestamps_are_rational_not_float() {
        let packet = MediaPacket {
            stream_id: StreamId(1),
            pts: Rational::new(3003, 30000),
            dts: None,
            duration: Rational::new(1001, 30000),
            keyframe: true,
            data: vec![0, 1, 2],
        };
        assert_eq!(packet.pts.map(|r| (r.num(), r.den())), Some((3003, 30000)));
    }
}

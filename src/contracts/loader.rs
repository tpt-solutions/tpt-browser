// SPDX-License-Identifier: MIT OR Apache-2.0
//! Resource loading capability (spec.txt §7.10).
//!
//! No engine crate performs I/O. Engine crates produce a `ResourceRequest` and
//! hand it to a `ResourceLoader`. The loader is a capability: a renderer without
//! the grant cannot load anything. Every request passes `tpt-websec` checks in
//! the network process before any bytes move.

use alloc::string::String;

/// What the requester needs the bytes for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    Document,
    Stylesheet,
    Image,
    Font,
    Media,
    TextTrack,
}

/// A request for one resource. Carries no I/O; it is a description only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceRequest {
    /// The URL as resolved by the requester (for example `tpt-css` for `url()`).
    pub url: String,
    pub kind: ResourceKind,
}

/// A handle to a pending request, returned by the loader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ResourceHandle(u64);

impl ResourceHandle {
    /// Wraps a loader-assigned id. Loaders own the numbering.
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// The loader-assigned id.
    pub const fn id(self) -> u64 {
        self.0
    }
}

/// The loader capability. Implemented in the network process.
pub trait ResourceLoader {
    fn request(&self, req: ResourceRequest) -> ResourceHandle;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Records requests. Used to show engine code only describes what it needs.
    struct RecordingLoader {
        seen: RefCell<Vec<ResourceRequest>>,
    }

    impl ResourceLoader for RecordingLoader {
        fn request(&self, req: ResourceRequest) -> ResourceHandle {
            let mut seen = self.seen.borrow_mut();
            seen.push(req);
            ResourceHandle::new(seen.len() as u64)
        }
    }

    #[test]
    fn requests_are_recorded_and_numbered_by_the_loader() {
        let loader = RecordingLoader {
            seen: RefCell::new(Vec::new()),
        };
        let h = loader.request(ResourceRequest {
            url: "https://example.invalid/app.css".to_owned(),
            kind: ResourceKind::Stylesheet,
        });
        assert_eq!(h.id(), 1);
        assert_eq!(loader.seen.borrow()[0].kind, ResourceKind::Stylesheet);
    }
}

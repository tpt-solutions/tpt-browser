// SPDX-License-Identifier: MIT OR Apache-2.0
//! Renderer-side view of authority (spec.txt §6, §7.10 rule 5, §7.12 rule 2).
//!
//! A renderer starts with no grants. It can act only through handles the broker
//! has issued to it. Phase 0 has no separate process, so this type models the
//! renderer's authority and does not run one.

use alloc::vec::Vec;

use crate::contracts::ipc::CapabilityHandle;
use crate::contracts::loader::ResourceKind;

use super::browser::{Broker, Grant};

/// A renderer's set of held handles.
#[derive(Debug, Default)]
pub struct Renderer {
    held: Vec<CapabilityHandle>,
}

impl Renderer {
    /// A renderer with no authority.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a handle the broker has handed over.
    pub fn accept(&mut self, handle: CapabilityHandle) {
        self.held.push(handle);
    }

    /// Whether this renderer can load resources of `kind` right now. Checks the
    /// broker, so a revoked grant stops counting.
    pub fn can_load(&self, broker: &Broker, kind: ResourceKind) -> bool {
        self.held
            .iter()
            .any(|h| broker.resolve(*h) == Some(&Grant::ResourceLoad(kind)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_renderer_has_no_authority() {
        let broker = Broker::new();
        let renderer = Renderer::new();
        assert!(!renderer.can_load(&broker, ResourceKind::Document));
    }

    #[test]
    fn grant_enables_load_and_revocation_removes_it() {
        let mut broker = Broker::new();
        let mut renderer = Renderer::new();
        let h = broker.issue(Grant::ResourceLoad(ResourceKind::Stylesheet));
        renderer.accept(h);
        assert!(renderer.can_load(&broker, ResourceKind::Stylesheet));
        assert!(
            !renderer.can_load(&broker, ResourceKind::Image),
            "a grant covers only its own kind"
        );
        broker.revoke(h);
        assert!(!renderer.can_load(&broker, ResourceKind::Stylesheet));
    }
}

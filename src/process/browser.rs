// SPDX-License-Identifier: MIT OR Apache-2.0
//! Browser-side capability broker (spec.txt §6, §7.12 rule 2).
//!
//! The broker is the only code that issues grants. A grant is recorded in the
//! broker's table, and the holder gets a handle. Revoking the grant makes every
//! copy of that handle stop resolving.

use crate::contracts::ipc::{CapabilityHandle, CapabilityTable};
use crate::contracts::loader::ResourceKind;

/// What a grant allows. The renderer holds handles, never these values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    /// Load resources of one kind. Actual loading happens in the network process.
    ResourceLoad(ResourceKind),
    /// A shared memory region of `bytes` bytes, granted and revocable.
    SharedRegion { bytes: u64 },
}

/// The broker. Owns the grant table.
#[derive(Debug, Default)]
pub struct Broker {
    grants: CapabilityTable<Grant>,
}

impl Broker {
    /// A broker with no grants issued.
    pub fn new() -> Self {
        Self::default()
    }

    /// Issues a grant and returns the handle that names it.
    pub fn issue(&mut self, grant: Grant) -> CapabilityHandle {
        self.grants.grant(grant)
    }

    /// The grant behind `handle`, or `None` if it was revoked or never issued.
    pub fn resolve(&self, handle: CapabilityHandle) -> Option<&Grant> {
        self.grants.resolve(handle)
    }

    /// Revokes the grant behind `handle`. A second call returns `None`.
    pub fn revoke(&mut self, handle: CapabilityHandle) -> Option<Grant> {
        self.grants.revoke(handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issued_grant_resolves_and_revoked_grant_does_not() {
        let mut broker = Broker::new();
        let h = broker.issue(Grant::ResourceLoad(ResourceKind::Image));
        assert_eq!(
            broker.resolve(h),
            Some(&Grant::ResourceLoad(ResourceKind::Image))
        );
        broker.revoke(h);
        assert_eq!(broker.resolve(h), None);
    }
}

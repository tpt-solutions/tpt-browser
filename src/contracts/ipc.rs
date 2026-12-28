// SPDX-License-Identifier: MIT OR Apache-2.0
//! IPC and capability contract (spec.txt §7.12). Types and checks only; no transport.
//!
//! - Every message is an [`Envelope`] with a version and kind. Decoding is
//!   fallible and bounded: the declared length is checked against a caller
//!   limit before any allocation.
//! - Capabilities are [`CapabilityHandle`]s issued by a [`CapabilityTable`].
//!   The handle's fields are private to this module, so code outside it cannot
//!   build a handle. A revoked handle resolves to `None`, and its slot is never
//!   reused.
//!
//! Cross-process unforgeability needs the OS transport to carry handles. That is
//! Phase 4 work. Within one process, the private constructor is the guarantee.

use alloc::vec::Vec;

/// Envelope format version this build speaks.
pub const ENVELOPE_VERSION: u16 = 1;

/// Header size in bytes: version (u16, BE), kind (u16, BE), payload length (u32, BE).
pub const ENVELOPE_HEADER_LEN: usize = 8;

/// A versioned, length-prefixed message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub version: u16,
    pub kind: u16,
    pub payload: Vec<u8>,
}

/// Why an envelope was rejected. Any of these means the sender is malformed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeError {
    /// Fewer bytes than the header declares, or fewer than a header.
    Truncated,
    /// Bytes beyond the declared payload.
    TrailingBytes,
    /// Declared payload is larger than the caller's limit.
    TooLarge { declared: u32, max: u32 },
    /// Version this build does not speak.
    UnsupportedVersion(u16),
    /// Payload too large for the u32 length field.
    PayloadTooLarge,
}

/// Encodes an envelope at the current version.
pub fn encode_envelope(kind: u16, payload: &[u8]) -> Result<Vec<u8>, EnvelopeError> {
    let len = u32::try_from(payload.len()).map_err(|_| EnvelopeError::PayloadTooLarge)?;
    let mut out = Vec::with_capacity(ENVELOPE_HEADER_LEN + payload.len());
    out.extend_from_slice(&ENVELOPE_VERSION.to_be_bytes());
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Decodes one envelope from exactly `bytes`.
///
/// `max_payload` is checked against the declared length before the payload is
/// copied, so a hostile length cannot force a large allocation.
pub fn decode_envelope(bytes: &[u8], max_payload: u32) -> Result<Envelope, EnvelopeError> {
    if bytes.len() < ENVELOPE_HEADER_LEN {
        return Err(EnvelopeError::Truncated);
    }
    let version = u16::from_be_bytes([bytes[0], bytes[1]]);
    let kind = u16::from_be_bytes([bytes[2], bytes[3]]);
    let declared = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);

    if version != ENVELOPE_VERSION {
        return Err(EnvelopeError::UnsupportedVersion(version));
    }
    if declared > max_payload {
        return Err(EnvelopeError::TooLarge {
            declared,
            max: max_payload,
        });
    }
    let body = &bytes[ENVELOPE_HEADER_LEN..];
    let declared_len = declared as usize;
    if body.len() < declared_len {
        return Err(EnvelopeError::Truncated);
    }
    if body.len() > declared_len {
        return Err(EnvelopeError::TrailingBytes);
    }
    Ok(Envelope {
        version,
        kind,
        payload: body.to_vec(),
    })
}

/// An unforgeable reference to a granted capability. Only [`CapabilityTable`]
/// constructs these. Fields are private to this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CapabilityHandle {
    index: u32,
    generation: u32,
}

/// Browser-side table of granted capabilities.
///
/// Slots are never reused. Revoking a grant bumps the slot's generation, so
/// every handle issued for it stops resolving.
#[derive(Debug)]
pub struct CapabilityTable<G> {
    slots: Vec<Slot<G>>,
}

#[derive(Debug)]
struct Slot<G> {
    generation: u32,
    grant: Option<G>,
}

impl<G> Default for CapabilityTable<G> {
    fn default() -> Self {
        Self { slots: Vec::new() }
    }
}

impl<G> CapabilityTable<G> {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a grant and returns its handle.
    ///
    /// Panics if more than `u32::MAX` grants are issued. Slots are never
    /// reused, so this is a hard limit.
    pub fn grant(&mut self, grant: G) -> CapabilityHandle {
        let index = u32::try_from(self.slots.len()).expect("capability slot overflow");
        self.slots.push(Slot {
            generation: 0,
            grant: Some(grant),
        });
        CapabilityHandle {
            index,
            generation: 0,
        }
    }

    /// The grant behind `handle`, or `None` if it is revoked or was never issued.
    pub fn resolve(&self, handle: CapabilityHandle) -> Option<&G> {
        self.slot(handle)?.grant.as_ref()
    }

    /// Revokes `handle`, returning the grant. A second call returns `None`.
    pub fn revoke(&mut self, handle: CapabilityHandle) -> Option<G> {
        let slot = self.slot_mut(handle)?;
        let grant = slot.grant.take()?;
        slot.generation = slot.generation.wrapping_add(1);
        Some(grant)
    }

    fn slot(&self, handle: CapabilityHandle) -> Option<&Slot<G>> {
        let slot = self.slots.get(handle.index as usize)?;
        (slot.generation == handle.generation).then_some(slot)
    }

    fn slot_mut(&mut self, handle: CapabilityHandle) -> Option<&mut Slot<G>> {
        let slot = self.slots.get_mut(handle.index as usize)?;
        (slot.generation == handle.generation).then_some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_round_trips() {
        let bytes = encode_envelope(7, b"hello").expect("encodes");
        let env = decode_envelope(&bytes, 64).expect("decodes");
        assert_eq!(env.version, ENVELOPE_VERSION);
        assert_eq!(env.kind, 7);
        assert_eq!(env.payload, b"hello");
    }

    #[test]
    fn short_input_is_truncated_not_a_panic() {
        assert_eq!(decode_envelope(&[], 64), Err(EnvelopeError::Truncated));
        assert_eq!(decode_envelope(&[0; 7], 64), Err(EnvelopeError::Truncated));
    }

    #[test]
    fn declared_length_over_limit_is_rejected_before_copy() {
        let mut bytes = encode_envelope(1, &[0; 4]).expect("encodes");
        bytes[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(
            decode_envelope(&bytes, 1024),
            Err(EnvelopeError::TooLarge {
                declared: u32::MAX,
                max: 1024
            })
        );
    }

    #[test]
    fn body_shorter_or_longer_than_declared_is_rejected() {
        let mut short = encode_envelope(1, &[0; 4]).expect("encodes");
        short.pop();
        assert_eq!(decode_envelope(&short, 64), Err(EnvelopeError::Truncated));

        let mut long = encode_envelope(1, &[0; 4]).expect("encodes");
        long.push(0);
        assert_eq!(
            decode_envelope(&long, 64),
            Err(EnvelopeError::TrailingBytes)
        );
    }

    #[test]
    fn unknown_version_is_rejected() {
        let mut bytes = encode_envelope(1, &[]).expect("encodes");
        bytes[0..2].copy_from_slice(&99u16.to_be_bytes());
        assert_eq!(
            decode_envelope(&bytes, 64),
            Err(EnvelopeError::UnsupportedVersion(99))
        );
    }

    /// Smoke test standing in for the IPC fuzz target (§7.12 rule 5): arbitrary
    /// bytes never panic the decoder, and anything it accepts re-encodes to the
    /// same bytes. Deterministic (xorshift with a fixed seed), so failures repeat.
    #[test]
    fn decoder_survives_arbitrary_bytes_and_accepted_input_round_trips() {
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut accepted = 0u32;
        for _ in 0..200_000 {
            let len = (next() % 48) as usize;
            let mut bytes: Vec<u8> = (0..len).map(|_| next() as u8).collect();
            // Bias half the inputs toward a valid header so the body paths run too.
            if len >= ENVELOPE_HEADER_LEN && next() % 2 == 0 {
                bytes[0..2].copy_from_slice(&ENVELOPE_VERSION.to_be_bytes());
                let body = (len - ENVELOPE_HEADER_LEN) as u32;
                bytes[4..8].copy_from_slice(&body.to_be_bytes());
            }
            if let Ok(env) = decode_envelope(&bytes, 64) {
                accepted += 1;
                let again = encode_envelope(env.kind, &env.payload).expect("fits");
                assert_eq!(again, bytes, "accepted input must round-trip");
            }
        }
        assert!(
            accepted > 0,
            "the biased inputs should produce some valid envelopes"
        );
    }

    #[test]
    fn granted_handle_resolves_until_revoked() {
        let mut table = CapabilityTable::new();
        let h = table.grant("network");
        assert_eq!(table.resolve(h), Some(&"network"));
        assert_eq!(table.revoke(h), Some("network"));
        assert_eq!(table.resolve(h), None, "revoked handle must not resolve");
        assert_eq!(table.revoke(h), None, "second revoke is a no-op");
    }

    #[test]
    fn revoked_slot_is_not_reused() {
        let mut table = CapabilityTable::new();
        let first = table.grant(1u8);
        table.revoke(first);
        let second = table.grant(2u8);
        assert_ne!(first, second);
        assert_eq!(table.resolve(first), None);
        assert_eq!(table.resolve(second), Some(&2));
    }

    #[test]
    fn handle_never_issued_resolves_to_none() {
        let table: CapabilityTable<u8> = CapabilityTable::new();
        // Handles are only constructible inside this module, so a test here can
        // only reach an invalid index by building one directly.
        let forged = CapabilityHandle {
            index: 3,
            generation: 0,
        };
        assert_eq!(table.resolve(forged), None);
    }
}

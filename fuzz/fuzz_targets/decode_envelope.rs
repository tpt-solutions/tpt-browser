// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fuzzes `decode_envelope` with arbitrary bytes and checks the round trip:
//! any envelope that decodes must re-encode to the same bytes.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tpt_browser::contracts::ipc::{decode_envelope, encode_envelope};

const MAX_PAYLOAD: u32 = 64 * 1024;

fuzz_target!(|data: &[u8]| {
    if let Ok(env) = decode_envelope(data, MAX_PAYLOAD) {
        let encoded = encode_envelope(env.kind, &env.payload)
            .expect("a decoded payload is within the u32 length field");
        assert_eq!(encoded.as_slice(), data, "decode/encode round trip changed the bytes");
        assert_eq!(env.version, tpt_browser::contracts::ipc::ENVELOPE_VERSION);
    }
});

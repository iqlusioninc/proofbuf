//! TAI64(N) (Temps Atomique International) timestamps
//!
//! In Proofbuf these are encoded as:
//!
//! ```text
//! message Timestamp {
//!     secs![0]: uint64,
//!     nanos[1]: uint64
//! }
//! ```

pub use tai64::Tai64N as Timestamp;

use crate::{
    Encoder, Message, Reader,
    decoder::{Decode, Decoder},
    digest::Digest,
    error::{self, Error},
    field,
};
use core::convert::TryInto;

impl Message for Timestamp {
    fn decode(decoder: &mut Decoder<impl Reader, impl Digest>) -> Result<Self, Error> {
        decoder.message(|decoder| {
            let secs: u64 = decoder.decode(0)?;
            let nanos: u64 = decoder.decode(1)?;

            if nanos > u32::MAX as u64 {
                return Err(error::Kind::Length.into());
            }

            let mut bytes = [0u8; 12];
            bytes[..8].copy_from_slice(&secs.to_le_bytes());
            bytes[8..].copy_from_slice(&(nanos as u32).to_le_bytes());
            bytes.try_into().map_err(|_| error::Kind::Builtin.into())
        })
    }

    fn encode<'a>(&self, buffer: &'a mut [u8]) -> Result<&'a [u8], Error> {
        let mut encoder = Encoder::new(buffer);
        let (secs, nanos) = tai64_to_ints(self);
        encoder.uint64(0, true, secs)?;
        encoder.uint64(1, false, nanos as u64)?;
        Ok(encoder.finish())
    }

    fn encoded_len(&self) -> usize {
        let (secs, nanos) = tai64_to_ints(self);
        field::length::uint64(0, secs) + field::length::uint64(1, nanos as u64)
    }
}

/// Convert a Timestamp timestamp to two integers
fn tai64_to_ints(tai64n: &Timestamp) -> (u64, u32) {
    let encoded = tai64n.to_bytes();
    let secs = u64::from_le_bytes(encoded[..8].try_into().unwrap());
    let nanos = u32::from_le_bytes(encoded[8..].try_into().unwrap());
    (secs, nanos)
}

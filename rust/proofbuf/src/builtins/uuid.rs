//! Universally unique identifiers.
//!
//! In Proofbuf these are encoded as:
//!
//! ```text
//! message UUID {
//!     value![0]: bytes(size = 16),
//! }
//! ```

pub use uuid::Uuid;

use crate::{
    Encoder, Message, Reader,
    decoder::{Decode, Decoder},
    digest::Digest,
    error::Error,
    field,
};

impl Message for Uuid {
    fn decode(decoder: &mut Decoder<impl Reader, impl Digest>) -> Result<Self, Error> {
        decoder.message(|decoder| decoder.decode(0).map(Uuid::from_bytes))
    }

    fn encode<'a>(&self, buffer: &'a mut [u8]) -> Result<&'a [u8], Error> {
        let mut encoder = Encoder::new(buffer);
        encoder.bytes(0, true, self.as_bytes())?;
        Ok(encoder.finish())
    }

    fn encoded_len(&self) -> usize {
        field::length::bytes(0, self.as_bytes())
    }
}

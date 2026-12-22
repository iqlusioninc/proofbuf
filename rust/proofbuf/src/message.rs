//! Proofbuf messages

// Conceptually inspired by the `prost::Message` trait:
// <https://github.com/tokio-rs/prost/blob/master/prost/src/message.rs>
//
// Copyright (c) 2017 Dan Burkert and released under the Apache 2.0 license.

use crate::{Error, Reader, decoder::Decoder};
use digest::Digest;

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Proofbuf messages.
///
/// Use the [`proofbuf::Message`] derive macro to implement this trait for
/// structs and enums.
///
/// [`proofbuf::Message`]: https://docs.rs/proofbuf/latest/proofbuf/derive.Message.html
pub trait Message {
    /// Decode one complete message within the current decoder boundary.
    /// Use [`Decoder::message`] to check completion in manual implementations.
    fn decode(decoder: &mut Decoder<impl Reader, impl Digest>) -> Result<Self, Error>
    where
        Self: Sized;

    /// Decode a complete slice using the default SHA-256 decoder.
    #[cfg(feature = "sha2")]
    fn from_bytes(input: &[u8]) -> Result<Self, Error>
    where
        Self: Sized,
    {
        let mut decoder = crate::Decoder::from_bytes(input);
        let value = Self::decode(&mut decoder)?;
        decoder.finish(value)
    }

    /// Encode this message as Proofbuf into the provided buffer, returning
    /// a slice containing the encoded message on success.
    fn encode<'a>(&self, buffer: &'a mut [u8]) -> Result<&'a [u8], Error>;

    /// Get the length of a message after being encoded as Proofbuf.
    fn encoded_len(&self) -> usize;

    /// Encode this message into a newly allocated byte vector.
    #[cfg(feature = "alloc")]
    fn encode_vec(&self) -> Result<Vec<u8>, Error> {
        let mut encoded = vec![0; self.encoded_len()];
        self.encode(&mut encoded)?;
        Ok(encoded)
    }
}

/// Elements of a message (used for errors)
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Element {
    /// Length delimiters for dynamically sized fields
    LengthDelimiter,

    /// Headers of sequences
    SequenceHeader,

    /// Tags identify the types of fields
    Tag,

    /// Field values (i.e. inside the body of a field value)
    Value,
}

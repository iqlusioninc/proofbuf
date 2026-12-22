//! Type-directed field decoding.

use super::{Decoder, Kind, Reader, Tag, WireType, canonical_string, sequence};
use crate::{Error, Message, string, vint64::signed::zigzag};
use digest::Digest;

/// Decode an owned field of type `T` at the expected tag.
pub trait Decode<T> {
    /// Consume the next field, checking its tag and wire type.
    fn decode(&mut self, tag: Tag) -> Result<T, Error>;
}

/// Borrow a field from a slice. The result lives as long as the original
/// input, so the decoder can advance independently.
pub trait DecodeRef<'i, T: ?Sized> {
    /// Consume the next field and borrow its contents.
    fn decode_ref(&mut self, tag: Tag) -> Result<&'i T, Error>;
}

/// Iterate over a length-delimited sequence of elements of type `T`.
pub trait DecodeSeq<T, R: Reader, D: Digest> {
    /// The iterator borrows the decoder until the sequence is consumed.
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, T, R, D>, Error>;
}

impl<R: Reader, D: Digest, T: Message> Decode<T> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<T, Error> {
        self.read_nested(tag, T::decode)
    }
}

impl<R: Reader, D: Digest> Decode<bool> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<bool, Error> {
        self.attempt(|decoder| {
            // Both boolean values are encoded entirely in the field header.
            let value = match decoder.take_header(tag, WireType::False)? {
                WireType::False => false,
                WireType::True => true,
                actual => return Err(actual.decoding_error()),
            };
            decoder.frame.hasher.tagged_boolean(tag, value);
            Ok(value)
        })
    }
}

impl<R: Reader, D: Digest> Decode<u64> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<u64, Error> {
        self.attempt(|decoder| {
            decoder.expect_header(tag, WireType::UInt64)?;
            let value = decoder.integer()?;
            decoder.frame.hasher.tagged_uint64(tag, value);
            Ok(value)
        })
    }
}

impl<R: Reader, D: Digest> Decode<i64> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<i64, Error> {
        self.attempt(|decoder| {
            decoder.expect_header(tag, WireType::SInt64)?;
            let value = zigzag::decode(decoder.integer()?);
            decoder.frame.hasher.tagged_sint64(tag, value);
            Ok(value)
        })
    }
}

impl<'i, D: Digest> DecodeRef<'i, [u8]> for Decoder<&'i [u8], D> {
    fn decode_ref(&mut self, tag: Tag) -> Result<&'i [u8], Error> {
        self.attempt(|decoder| decoder.borrow_field(tag, WireType::Bytes))
    }
}

impl<'i, D: Digest> DecodeRef<'i, str> for Decoder<&'i [u8], D> {
    fn decode_ref(&mut self, tag: Tag) -> Result<&'i str, Error> {
        self.attempt(|decoder| canonical_string(decoder.borrow_field(tag, WireType::String)?))
    }
}

impl<R: Reader, D: Digest, const N: usize> Decode<[u8; N]> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<[u8; N], Error> {
        self.attempt(|decoder| {
            if decoder.field_len(tag, WireType::Bytes)? != N {
                return Err(Kind::Length.into());
            }
            let mut bytes = [0; N];
            decoder.read_payload(&mut bytes)?;
            Ok(bytes)
        })
    }
}

impl<R: Reader, D: Digest> Decoder<R, D> {
    fn read_bounded<const N: usize>(
        &mut self,
        tag: Tag,
        ty: WireType,
    ) -> Result<heapless::Vec<u8, N>, Error> {
        let len = self.field_len(tag, ty)?;
        let mut bytes = heapless::Vec::new();
        bytes.resize(len, 0).map_err(|_| Kind::Length)?;
        self.read_payload(&mut bytes)?;
        Ok(bytes)
    }

    #[cfg(feature = "alloc")]
    fn read_owned(&mut self, tag: Tag, ty: WireType) -> Result<alloc::vec::Vec<u8>, Error> {
        // Check the active bound before reserving storage for a wire length.
        let len = self.field_len(tag, ty)?;
        let mut bytes = alloc::vec::Vec::new();
        bytes.try_reserve_exact(len).map_err(|_| Kind::Length)?;
        bytes.resize(len, 0);
        self.read_payload(&mut bytes)?;
        Ok(bytes)
    }
}

impl<R: Reader, D: Digest, const N: usize> Decode<heapless::Vec<u8, N>> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<heapless::Vec<u8, N>, Error> {
        self.attempt(|decoder| decoder.read_bounded(tag, WireType::Bytes))
    }
}

impl<R: Reader, D: Digest, const N: usize> Decode<heapless::String<N>> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<heapless::String<N>, Error> {
        self.attempt(|decoder| {
            let bytes = decoder.read_bounded(tag, WireType::String)?;
            let text = heapless::String::from_utf8(bytes).map_err(|e| Kind::Utf8 {
                valid_up_to: e.valid_up_to(),
            })?;
            string::ensure_canonical(&text)?;
            Ok(text)
        })
    }
}

#[cfg(feature = "alloc")]
impl<R: Reader, D: Digest> Decode<alloc::vec::Vec<u8>> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<alloc::vec::Vec<u8>, Error> {
        self.attempt(|decoder| decoder.read_owned(tag, WireType::Bytes))
    }
}

#[cfg(feature = "alloc")]
impl<R: Reader, D: Digest> Decode<alloc::string::String> for Decoder<R, D> {
    fn decode(&mut self, tag: Tag) -> Result<alloc::string::String, Error> {
        self.attempt(|decoder| {
            let bytes = decoder.read_owned(tag, WireType::String)?;
            let text = alloc::string::String::from_utf8(bytes).map_err(|e| Kind::Utf8 {
                valid_up_to: e.utf8_error().valid_up_to(),
            })?;
            string::ensure_canonical(&text)?;
            Ok(text)
        })
    }
}

impl<R: Reader, D: Digest, T: Message> DecodeSeq<T, R, D> for Decoder<R, D> {
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, T, R, D>, Error> {
        sequence::Iter::new(self, tag, WireType::Message)
    }
}

impl<R: Reader, D: Digest> DecodeSeq<u64, R, D> for Decoder<R, D> {
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, u64, R, D>, Error> {
        sequence::Iter::new(self, tag, WireType::UInt64)
    }
}

impl<R: Reader, D: Digest> DecodeSeq<i64, R, D> for Decoder<R, D> {
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, i64, R, D>, Error> {
        sequence::Iter::new(self, tag, WireType::SInt64)
    }
}

impl<'i, D: Digest> DecodeSeq<&'i [u8], &'i [u8], D> for Decoder<&'i [u8], D> {
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, &'i [u8], &'i [u8], D>, Error> {
        sequence::Iter::new(self, tag, WireType::Bytes)
    }
}

impl<'i, D: Digest> DecodeSeq<&'i str, &'i [u8], D> for Decoder<&'i [u8], D> {
    fn decode_seq(&mut self, tag: Tag) -> Result<sequence::Iter<'_, &'i str, &'i [u8], D>, Error> {
        sequence::Iter::new(self, tag, WireType::String)
    }
}

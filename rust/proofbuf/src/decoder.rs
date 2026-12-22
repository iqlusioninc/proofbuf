//! Decoding over a bounded [`Reader`].
//!
//! A message, its children, and its sequences all use the same reader.
//! Only the active bounds, field order, and ValueHash state change when
//! decoding enters a nested value.

mod nested;
pub mod sequence;
mod traits;

pub use self::traits::{Decode, DecodeRef, DecodeSeq};

use self::nested::{Frame, Nested};
use crate::{
    Error, Reader,
    error::Kind,
    field::{Header, Tag, WireType},
    message::Element,
    string, vint64,
};
use core::str;
use digest::Digest;

/// A Proofbuf decoder over a byte source `R` using digest algorithm `D`.
///
/// For SHA-256, use the `proofbuf::Decoder<R>` alias. Start with
/// [`Self::from_bytes`] for a slice or [`Self::new`] for another reader.
/// Slices support zero-copy [`DecodeRef`]. Any reader can fill caller-owned
/// buffers with [`Self::read_bytes`] and [`Self::read_string`].
///
/// Each nested message temporarily narrows the input and starts a fresh
/// ValueHash. At most 16 messages (including the root) may be active.
/// An error during decoding invalidates the decoder. Reads never rewind.
pub struct Decoder<R, D: Digest> {
    reader: R,
    position: usize,
    depth: u8,
    failed: bool,
    frame: Frame<D>,
}

impl<'i, D: Digest> Decoder<&'i [u8], D> {
    /// Decode directly from a borrowed slice.
    pub fn from_bytes(bytes: &'i [u8]) -> Self {
        Self::new(bytes)
    }

    /// Borrow the payload from the original input, independent of the
    /// decoder borrow, so subsequent fields can be read while it is live.
    fn borrow_field(&mut self, tag: Tag, ty: WireType) -> Result<&'i [u8], Error> {
        let len = self.field_len(tag, ty)?;
        self.borrow_payload(len)
    }

    fn borrow_payload(&mut self, len: usize) -> Result<&'i [u8], Error> {
        let (bytes, tail) = self.reader.split_at_checked(len).ok_or(Kind::Length)?;
        self.reader = tail;
        self.position += len;
        self.frame.hasher.update(bytes);
        Ok(bytes)
    }
}

impl<R: Reader, D: Digest> Decoder<R, D> {
    /// Take ownership of a reader. Its remaining length bounds the root message.
    pub fn new(reader: R) -> Self {
        let frame = Frame::new(reader.remaining_len());
        Self {
            reader,
            frame,
            position: 0,
            depth: 1,
            failed: false,
        }
    }

    /// Bytes in successful reads, including any header read ahead.
    /// After an I/O error the source itself may have advanced further.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Number of unread bytes within the current boundary.
    pub fn remaining_len(&self) -> usize {
        self.frame.end - self.position
    }

    /// Have all fields in the current message been consumed successfully?
    pub fn is_finished(&self) -> bool {
        !self.failed && !self.frame.sequence && self.frame.consumed(self.position)
    }

    /// Check that no bytes or pending fields remain in this message.
    pub fn ensure_finished(&self) -> Result<(), Error> {
        self.check_message()?;
        if !self.frame.consumed(self.position) {
            return Err(Kind::TrailingData.position(self.position));
        }
        Ok(())
    }

    /// Return the result only if the entire message was consumed.
    pub fn finish<T>(self, value: T) -> Result<T, Error> {
        self.ensure_finished()?;
        Ok(value)
    }

    /// Decode a complete message, rejecting ignored fields and trailing bytes.
    ///
    /// Use this in a hand-written [`Message::decode`](crate::Message::decode)
    /// implementation to propagate errors from field conversions as well as reads.
    pub fn message<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.attempt(|decoder| {
            let value = f(decoder)?;
            decoder.ensure_finished()?;
            Ok(value)
        })
    }

    /// Read a tagged, length-delimited message using the same decoder.
    ///
    /// The callback must consume exactly the child message. The parent
    /// receives the child's digest only when the callback succeeds.
    pub fn read_nested<T>(
        &mut self,
        tag: Tag,
        f: impl FnOnce(&mut Self) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.attempt(|decoder| {
            decoder.expect_header(tag, WireType::Message)?;
            decoder.nested_message(Some(tag), f)
        })
    }

    /// Inspect the next field for enum dispatch. Repeated calls return the
    /// same tag without rereading bytes or hashing the header twice.
    pub fn peek_tag(&mut self) -> Result<Tag, Error> {
        self.attempt(|decoder| Ok(decoder.header()?.tag))
    }

    /// Copy the completed message's ValueHash into an exact-sized buffer.
    pub fn fill_digest(&mut self, out: &mut [u8]) -> Result<(), Error> {
        self.attempt(|decoder| {
            decoder.ensure_finished()?;
            if out.len() != <D as Digest>::output_size() {
                return Err(Kind::Hashing.into());
            }
            out.copy_from_slice(decoder.frame.digest());
            Ok(())
        })
    }

    /// Read a bytes field into the start of `out`, returning the filled slice.
    pub fn read_bytes<'o>(&mut self, tag: Tag, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        self.attempt(|decoder| decoder.read_field(tag, WireType::Bytes, out))
    }

    /// Read a string into `out`, checking UTF-8 and Proofbuf normalization.
    pub fn read_string<'o>(&mut self, tag: Tag, out: &'o mut [u8]) -> Result<&'o str, Error> {
        self.attempt(|decoder| canonical_string(decoder.read_field(tag, WireType::String, out)?))
    }

    fn check_message(&self) -> Result<(), Error> {
        // A sequence iterator holds the only valid access to its elements.
        // Forgetting it must never expose those bytes as message fields.
        if self.failed || self.frame.sequence {
            return Err(Kind::Failed.position(self.position));
        }
        Ok(())
    }

    /// Record the first error even when a caller catches it and continues.
    fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        self.check_message()?;
        f(self).map_err(|err| self.fail(err))
    }

    fn fail(&mut self, err: Error) -> Error {
        self.failed = true;
        err.at_position(self.position)
    }

    /// All copying reads go through this boundary check. Check before
    /// touching the reader so even a partial read cannot reach a sibling.
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        if self.failed {
            return Err(Kind::Failed.into());
        }
        let len = out.len();
        if len > self.remaining_len() {
            return Err(Kind::Length.into());
        }
        if len == 0 {
            return Ok(out);
        }
        let bytes = self.reader.read(out)?;
        if bytes.len() != len {
            return Err(Kind::Length.into());
        }
        self.position += len;
        Ok(bytes)
    }

    /// Only the first byte is needed to size a vint64. Read the rest
    /// in one operation and reuse the codec's canonicality checks.
    fn integer(&mut self) -> Result<u64, Error> {
        let mut buf = [0; vint64::MAX_BYTES];
        self.read(&mut buf[..1])?;
        let len = vint64::decoded_len(buf[0]);
        if len == 1 {
            return Ok(u64::from(buf[0] >> 1));
        }
        self.read(&mut buf[1..len])?;
        Ok(vint64::decode(&mut &buf[..len])?)
    }

    fn header(&mut self) -> Result<Header, Error> {
        if let Some(header) = self.frame.pending {
            return Ok(header);
        }

        let header = Header::from(self.integer()?);
        if self.frame.last_tag.is_some_and(|tag| header.tag <= tag) {
            return Err(Kind::Order { tag: header.tag }.into());
        }
        self.frame.pending = Some(header);
        Ok(header)
    }

    fn take_header(&mut self, tag: Tag, wanted: WireType) -> Result<WireType, Error> {
        #[cfg(feature = "log")]
        log::trace!("depth={} [{}]: {:?}?", self.depth, tag, wanted);

        let header = self.header()?;
        if header.tag != tag {
            return Err(Kind::Decode {
                element: Element::Tag,
                wire_type: wanted,
            }
            .into());
        }
        self.frame.pending = None;
        self.frame.last_tag = Some(tag);
        Ok(header.wire_type)
    }

    fn expect_header(&mut self, tag: Tag, wanted: WireType) -> Result<(), Error> {
        let actual = self.take_header(tag, wanted)?;
        if actual != wanted {
            return Err(Kind::UnexpectedWireType { actual, wanted }.into());
        }
        Ok(())
    }

    /// Reject lengths that do not fit on this target or in the current scope.
    fn checked_len(&self, len: u64, wire_type: WireType) -> Result<usize, Error> {
        let len = usize::try_from(len).map_err(|_| Kind::Length)?;
        if len > self.remaining_len() {
            return Err(Kind::Truncated {
                remaining: len - self.remaining_len(),
                wire_type,
            }
            .into());
        }
        Ok(len)
    }

    fn length(&mut self, ty: WireType) -> Result<usize, Error> {
        let len = self.integer()?;
        self.checked_len(len, ty)
    }

    fn field_len(&mut self, tag: Tag, ty: WireType) -> Result<usize, Error> {
        self.expect_header(tag, ty)?;
        let len = self.length(ty)?;
        self.frame.hasher.tag(tag);
        self.frame.hasher.dynamically_sized_value(ty, len);
        Ok(len)
    }

    fn read_field<'o>(
        &mut self,
        tag: Tag,
        ty: WireType,
        out: &'o mut [u8],
    ) -> Result<&'o [u8], Error> {
        let len = self.field_len(tag, ty)?;
        self.read_payload(out.get_mut(..len).ok_or(Kind::Length)?)
    }

    /// Only payload bytes enter the transcript. Lengths use the fixed-width
    /// representation written by `field_len`, independent of their wire encoding.
    fn read_payload<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        let bytes = self.read(out)?;
        self.frame.hasher.update(bytes);
        Ok(bytes)
    }
}

fn canonical_string(bytes: &[u8]) -> Result<&str, Error> {
    let text = str::from_utf8(bytes).map_err(|e| Kind::Utf8 {
        valid_up_to: e.valid_up_to(),
    })?;
    string::ensure_canonical(text)
}

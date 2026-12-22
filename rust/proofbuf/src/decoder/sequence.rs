//! Bounded sequence decoding.

use super::{Decoder, Kind, Nested, Reader, Tag, WireType};
use crate::{Error, Message, vint64::signed::zigzag};
use core::marker::PhantomData;
use digest::Digest;

/// A streaming sequence. Consume all items before returning to the parent
/// message. Dropping a partially read sequence invalidates the decoder.
#[must_use = "consume the sequence before decoding the next field"]
pub struct Iter<'a, T, R, D: Digest> {
    scope: Option<Nested<'a, R, D>>,
    tag: Tag,
    marker: PhantomData<T>,
}

impl<'a, T, R: Reader, D: Digest> Iter<'a, T, R, D> {
    pub(super) fn new(
        decoder: &'a mut Decoder<R, D>,
        tag: Tag,
        wanted: WireType,
    ) -> Result<Self, Error> {
        let len = decoder.attempt(|decoder| {
            decoder.expect_header(tag, WireType::Sequence)?;
            let header = decoder.integer()?;
            let actual = WireType::from_unmasked(header);
            if actual != wanted {
                return Err(Kind::UnexpectedWireType { actual, wanted }.into());
            }

            // The sequence header packs its byte length above the low
            // four bits, which contain the element type and a reserved bit.
            decoder.checked_len(header >> 4, WireType::Sequence)
        })?;

        let mut iter = Self {
            scope: Some(Nested::sequence(decoder, len, wanted)),
            tag,
            marker: PhantomData,
        };
        if len == 0 {
            iter.finish()?;
        }
        Ok(iter)
    }

    fn finish(&mut self) -> Result<(), Error> {
        if let Some(scope) = self.scope.take() {
            scope.finish(|parent, digest| {
                parent.tag(self.tag);
                parent.fixed_size_value(WireType::Sequence, digest);
            })?;
        }
        Ok(())
    }

    /// Commit as soon as the final item succeeds, even if the caller never
    /// polls for None. After an error return it once and discard the scope.
    fn next_with(
        &mut self,
        f: impl FnOnce(&mut Decoder<R, D>) -> Result<T, Error>,
    ) -> Option<Result<T, Error>> {
        let scope = self.scope.as_mut()?;
        match f(scope.decoder) {
            Ok(item) => {
                if scope.decoder.remaining_len() == 0 {
                    return Some(self.finish().map(|()| item));
                }
                Some(Ok(item))
            }
            Err(err) => {
                let err = scope.decoder.fail(err);
                self.scope = None;
                Some(Err(err))
            }
        }
    }
}

impl<T: Message, R: Reader, D: Digest> Iterator for Iter<'_, T, R, D> {
    type Item = Result<T, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|decoder| decoder.nested_message(None, T::decode))
    }
}

impl<R: Reader, D: Digest> Iterator for Iter<'_, u64, R, D> {
    type Item = Result<u64, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|decoder| {
            let value = decoder.integer()?;
            decoder.frame.hasher.uint64(value);
            Ok(value)
        })
    }
}

impl<R: Reader, D: Digest> Iterator for Iter<'_, i64, R, D> {
    type Item = Result<i64, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|decoder| {
            let value = zigzag::decode(decoder.integer()?);
            decoder.frame.hasher.sint64(value);
            Ok(value)
        })
    }
}

impl<'i, D: Digest> Decoder<&'i [u8], D> {
    fn borrow_element(&mut self, ty: WireType) -> Result<&'i [u8], Error> {
        let len = self.length(ty)?;
        self.frame.hasher.dynamically_sized_value(ty, len);
        self.borrow_payload(len)
    }
}

impl<'i, D: Digest> Iterator for Iter<'_, &'i [u8], &'i [u8], D> {
    type Item = Result<&'i [u8], Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|decoder| decoder.borrow_element(WireType::Bytes))
    }
}

impl<'i, D: Digest> Iterator for Iter<'_, &'i str, &'i [u8], D> {
    type Item = Result<&'i str, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|decoder| super::canonical_string(decoder.borrow_element(WireType::String)?))
    }
}

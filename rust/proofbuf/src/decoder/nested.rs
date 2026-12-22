//! A nested message or sequence temporarily owns the active decoder bounds.

use super::{Decoder, Kind, Reader, Tag, WireType};
use crate::{
    Error,
    field::Header,
    valuehash::{DigestOutput, Hasher},
};
use core::mem;
use digest::Digest;

/// State local to one message or sequence. The reader and absolute
/// position belong to the decoder and continue forward across scopes.
pub(super) struct Frame<D: Digest> {
    pub(super) end: usize,
    pub(super) last_tag: Option<Tag>,
    pub(super) pending: Option<Header>,
    pub(super) sequence: bool,
    pub(super) hasher: Hasher<D>,
    digest: Option<DigestOutput<D>>,
}

impl<D: Digest> Frame<D> {
    pub(super) fn new(end: usize) -> Self {
        Self {
            end,
            last_tag: None,
            pending: None,
            sequence: false,
            hasher: Hasher::new(),
            digest: None,
        }
    }

    pub(super) fn consumed(&self, position: usize) -> bool {
        position == self.end && self.pending.is_none()
    }

    /// A derived digest field and the enclosing message need the same
    /// result. Finalize once even for digests that do not implement Clone.
    pub(super) fn digest(&mut self) -> &DigestOutput<D> {
        self.digest
            .get_or_insert_with(|| mem::take(&mut self.hasher).finalize())
    }
}

/// Save the parent on the call stack without wrapping the reader in a new
/// type at every level. An abandoned scope always invalidates the decoder.
pub(super) struct Nested<'a, R, D: Digest> {
    pub(super) decoder: &'a mut Decoder<R, D>,
    parent: Frame<D>,
    completed: bool,
}

impl<'a, R: Reader, D: Digest> Nested<'a, R, D> {
    fn enter(decoder: &'a mut Decoder<R, D>, child: Frame<D>) -> Self {
        debug_assert!(child.end <= decoder.frame.end);
        let parent = mem::replace(&mut decoder.frame, child);
        Self {
            decoder,
            parent,
            completed: false,
        }
    }

    pub(super) fn sequence(decoder: &'a mut Decoder<R, D>, len: usize, ty: WireType) -> Self {
        let mut child = Frame::new(decoder.position + len);
        child.sequence = true;
        // Even an empty sequence commits to its element type.
        child.hasher.update(&[ty.to_u8()]);
        Self::enter(decoder, child)
    }

    /// Only a complete child can contribute to its parent's ValueHash.
    pub(super) fn finish(
        mut self,
        commit: impl FnOnce(&mut Hasher<D>, &DigestOutput<D>),
    ) -> Result<(), Error> {
        if self.decoder.failed {
            return Err(Kind::Failed.into());
        }
        if !self.decoder.frame.consumed(self.decoder.position) {
            return Err(Kind::TrailingData.position(self.decoder.position));
        }
        commit(&mut self.parent.hasher, self.decoder.frame.digest());
        self.completed = true;
        Ok(())
    }
}

impl<R, D: Digest> Drop for Nested<'_, R, D> {
    fn drop(&mut self) {
        if !self.decoder.frame.sequence {
            self.decoder.depth -= 1;
        }
        mem::swap(&mut self.decoder.frame, &mut self.parent);
        self.decoder.failed |= !self.completed;
    }
}

impl<R: Reader, D: Digest> Decoder<R, D> {
    /// A message field and an untagged sequence element share the same
    /// length-delimited body. Only fields contribute a tag to ValueHash.
    pub(super) fn nested_message<T>(
        &mut self,
        tag: Option<Tag>,
        f: impl FnOnce(&mut Self) -> Result<T, Error>,
    ) -> Result<T, Error> {
        const MAX_DEPTH: u8 = 16;
        if self.depth >= MAX_DEPTH {
            return Err(Kind::NestingDepth.into());
        }
        let len = self.length(WireType::Message)?;
        if let Some(tag) = tag {
            self.frame.hasher.tag(tag);
        }
        self.frame
            .hasher
            .dynamically_sized_value(WireType::Message, len);

        let child = Frame::new(self.position + len);
        self.depth += 1;
        let scope = Nested::enter(self, child);
        let value = f(scope.decoder)?;
        scope.finish(|parent, digest| {
            // Preserve the original ValueHash transcript. A tagged message
            // repeats its tag and type before the digest. Sequence elements
            // append just the digest after the length record.
            if let Some(tag) = tag {
                parent.tag(tag);
                parent.fixed_size_value(WireType::Message, digest);
            } else {
                parent.update(digest);
            }
        })?;
        Ok(value)
    }
}

//! Sources of Proofbuf bytes.

use crate::{Error, error::Kind};

/// An input with a known number of bytes left to read.
///
/// The reader only supplies bytes. The [decoder](crate::decoder::Decoder)
/// checks field order, enforces lengths, and computes ValueHash. A reader can
/// assemble an exact read from multiple chunks without buffering a message.
pub trait Reader {
    /// Fill `out` exactly and return it as an immutable slice.
    ///
    /// On success, reduce [`Self::remaining_len`] by `out.len()`. On error
    /// the reader may have advanced. The decoder will reject subsequent reads.
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error>;

    /// Number of unread bytes in the entire input, including enclosing messages.
    fn remaining_len(&self) -> usize;

    /// Wrap this reader in a decoder using SHA-256.
    #[cfg(feature = "sha2")]
    fn into_decoder(self) -> crate::Decoder<Self>
    where
        Self: Sized,
    {
        crate::Decoder::new(self)
    }
}

impl Reader for &[u8] {
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        let (head, tail) = self.split_at_checked(out.len()).ok_or(Kind::Length)?;
        out.copy_from_slice(head);
        *self = tail;
        Ok(out)
    }

    fn remaining_len(&self) -> usize {
        self.len()
    }
}

impl<R: Reader + ?Sized> Reader for &mut R {
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        (**self).read(out)
    }

    fn remaining_len(&self) -> usize {
        (**self).remaining_len()
    }
}

/// Read one message of known length from a [`std::io::Read`] source.
///
/// Use a trusted frame limit when accepting lengths from the network.
/// Borrowing a stream leaves it positioned at the next frame after a
/// successful decode.
///
/// ```
/// # #[cfg(feature = "sha2")]
/// # {
/// use proofbuf::{Reader, decoder::Decode, reader::IoReader};
///
/// let mut stream = &[5, 85, 0xff][..];
/// let mut decoder = IoReader::new(&mut stream, 2).into_decoder();
/// let value: u64 = decoder.decode(0)?;
/// assert_eq!(decoder.finish(value)?, 42);
/// assert_eq!(stream, &[0xff]);
/// # }
/// # Ok::<(), proofbuf::Error>(())
/// ```
#[cfg(feature = "std")]
pub struct IoReader<R> {
    source: R,
    remaining: usize,
}

#[cfg(feature = "std")]
impl<R: std::io::Read> IoReader<R> {
    /// Read at most `len` bytes from `source`, without prefetching the message.
    pub fn new(source: R, len: usize) -> Self {
        Self {
            source,
            remaining: len,
        }
    }
}

#[cfg(feature = "std")]
impl<R: std::io::Read> Reader for IoReader<R> {
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        let remaining = self.remaining.checked_sub(out.len()).ok_or(Kind::Length)?;
        self.source
            .read_exact(out)
            .map_err(|err| Kind::Io(err.kind()))?;
        self.remaining = remaining;
        Ok(out)
    }

    fn remaining_len(&self) -> usize {
        self.remaining
    }
}

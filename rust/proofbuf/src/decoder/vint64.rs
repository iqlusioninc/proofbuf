//! Decoder for `vint64` values

pub(crate) use crate::vint64::signed::zigzag;

use crate::error::Error;
use crate::vint64;

/// Decoder for `vint64` values
#[derive(Clone, Debug, Default)]
pub struct Decoder {
    /// Length of the field header `vint64` (if known)
    length: Option<usize>,

    /// Position we are at reading in the input buffer
    pos: usize,

    /// Incoming data buffer
    buffer: [u8; vint64::MAX_BYTES],
}

impl Decoder {
    /// Create a new [`Decoder`]
    pub fn new() -> Self {
        Self::default()
    }

    /// Decode a `vint64` from the incoming data
    pub fn decode(&mut self, input: &mut &[u8]) -> Result<Option<u64>, Error> {
        if let Some(length) = self.length {
            self.fill_buffer(length, input);
            return self.maybe_decode(length);
        }

        // Complete fields can be read directly, including the common single-byte header.
        let Some(&first) = input.first() else {
            return Ok(None);
        };
        let length = vint64::decoded_len(first);
        if input.len() >= length {
            return Ok(Some(vint64::decode(input)?));
        }

        // Only fragmented fields need to survive across calls.
        self.length = Some(length);
        self.fill_buffer(length, input);
        Ok(None)
    }

    /// Buffer up to the end of the current integer.
    fn fill_buffer(&mut self, length: usize, input: &mut &[u8]) {
        let remaining = length.checked_sub(self.pos).unwrap();

        if input.len() < remaining {
            let new_pos = self.pos.checked_add(input.len()).unwrap();
            self.buffer[self.pos..new_pos].copy_from_slice(input);
            self.pos = new_pos;
            *input = &[];
        } else {
            self.buffer[self.pos..length].copy_from_slice(&input[..remaining]);
            self.pos += remaining;
            *input = &input[remaining..];
        }
    }

    /// Attempt to decode the internal buffer if we've read its full contents
    fn maybe_decode(&self, length: usize) -> Result<Option<u64>, Error> {
        if self.pos < length {
            return Ok(None);
        }

        let mut buffer = &self.buffer[..length];
        vint64::decode(&mut buffer).map(Some).map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::{Decoder, vint64};

    #[test]
    fn every_width_and_split() {
        for width in 1..=9 {
            let min = if width == 1 {
                0
            } else {
                1 << (7 * (width - 1))
            };
            let max = if width == 9 {
                u64::MAX
            } else {
                (1 << (7 * width)) - 1
            };
            for value in [min, max] {
                let encoded = vint64::encode(value);
                assert_eq!(encoded.as_ref().len(), width);
                let mut bytes = [0xff; 17];
                bytes[..width].copy_from_slice(encoded.as_ref());
                for split in 0..width {
                    let mut decoder = Decoder::new();
                    let mut head = &bytes[..split];
                    assert_eq!(decoder.decode(&mut head).unwrap(), None);
                    assert!(head.is_empty());
                    let mut tail = &bytes[split..];
                    assert_eq!(decoder.decode(&mut tail).unwrap(), Some(value));
                    assert_eq!(tail, &bytes[width..]);
                }
            }
        }
    }
}

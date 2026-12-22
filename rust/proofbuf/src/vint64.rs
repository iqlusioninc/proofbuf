//! `vint64`: simple and efficient variable-length integer encoding.
//!
//! # About
//!
//! This module implements a variable-length encoding for 64-bit little endian
//! integers (sometimes also referred to as a variable-length quantity, or "VLQ")
//! with the following properties:
//!
//! - Capable of expressing the full 64-bit integer range with a maximum of 9 bytes
//! - Total length of a `vint64` can be determined via the first byte alone
//! - No loops required to encode/decode
//!
//! Integers serialized as unsigned `vint64` are (up to) 64-bit unsigned little
//! endian integers, with the `[0, (2⁶⁴)−1]` range supported.
//!
//! They have serialized lengths from 1 byte to 9 bytes depending on what value
//! they're representing. The number of remaining bytes is stored in the leading
//! byte, indicated by the number of trailing zeroes in that byte.
//!
//! Below is an example of how prefix bits signal the length of the integer value
//! which follows:
//!
//! | Prefix     | Precision | Total Bytes |
//! |------------|-----------|-------------|
//! | `xxxxxxx1` | 7 bits    | 1 byte      |
//! | `xxxxxx10` | 14 bits   | 2 bytes     |
//! | `xxxxx100` | 21 bits   | 3 bytes     |
//! | `xxxx1000` | 28 bits   | 4 bytes     |
//! | `xxx10000` | 35 bits   | 5 bytes     |
//! | `xx100000` | 42 bits   | 6 bytes     |
//! | `x1000000` | 49 bits   | 7 bytes     |
//! | `10000000` | 56 bits   | 8 bytes     |
//! | `00000000` | 64 bits   | 9 bytes     |
//!
//! All arithmetic needed to serialize and deserialize `vint64` can be performed
//! using only 64-bit integers. The case of the prefix byte being all-zero is
//! a special case, and any remaining arithmetic is performed on the remaining
//! bytes.
//!
//! Some precedent for this sort of encoding can be found in the
//! [Extensible Binary Meta Language] (used by e.g. the [Matroska]
//! media container format), however note that the specific type of "vint"
//! used by that format still requires a loop to decode.
//!
//! # Usage
//!
//! ```
//! use proofbuf::vint64;
//! // Encode a 64-bit integer as a vint64
//! let encoded = vint64::encode(42);
//! assert_eq!(encoded.as_ref(), &[0x55]);
//!
//! // Get the length of a `vint64` from its first byte.
//! // NOTE: this is inclusive of the first byte itself.
//! let encoded_len = vint64::decoded_len(encoded.as_ref()[0]);
//!
//! // Decode an encoded vint64 with trailing data
//! let mut slice: &[u8] = &[0x55, 0xde, 0xad, 0xbe, 0xef];
//! let decoded = vint64::decode(&mut slice).unwrap();
//! assert_eq!(decoded, 42);
//! assert_eq!(slice, &[0xde, 0xad, 0xbe, 0xef]);
//!
//! // Zigzag encoding can be used to encode signed vint64s.
//! // Decode with `vint64::signed::decode`.
//! let signed = vint64::signed::encode(-42);
//! assert_eq!(signed.as_ref(), &[0xa7]);
//! ```
//!
//! [Extensible Binary Meta Language]: https://en.wikipedia.org/wiki/Extensible_Binary_Meta_Language
//! [Matroska]: https://www.matroska.org/

mod error;
pub mod signed;

pub use self::error::Error;

use core::{
    convert::TryFrom,
    fmt::{self, Debug},
};

/// Maximum length of a `vint64` in bytes
pub const MAX_BYTES: usize = 9;

/// `vint64`: serialized variable-width 64-bit integers.
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VInt64 {
    /// Encoded length in bytes
    length: u8,

    /// Serialized variable-width integer
    bytes: [u8; MAX_BYTES],
}

impl AsRef<[u8]> for VInt64 {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        &self.bytes[..self.length as usize]
    }
}

impl Debug for VInt64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut bytes_ref = self.as_ref();
        write!(f, "VInt64({})", decode(&mut bytes_ref).unwrap())
    }
}

impl From<u64> for VInt64 {
    #[inline]
    fn from(value: u64) -> VInt64 {
        encode(value)
    }
}

impl From<i64> for VInt64 {
    #[inline]
    fn from(value: i64) -> VInt64 {
        signed::zigzag::encode(value).into()
    }
}

impl TryFrom<&[u8]> for VInt64 {
    type Error = Error;

    #[inline]
    fn try_from(slice: &[u8]) -> Result<Self, Error> {
        let mut slice_ref = slice;
        decode(&mut slice_ref).map(VInt64::from)
    }
}

/// Get the length of an encoded `vint64` for the given value in bytes.
#[inline]
pub const fn encoded_len(value: u64) -> usize {
    // Like Prost's encoded_len_varint, use the highest set bit to count
    // seven-bit groups. Setting bit zero assigns zero to the first group.
    // Bit 56 starts the ninth byte, whose full payload also covers bit 63.
    let highest = (value | 1).ilog2();
    if highest >= 56 {
        9
    } else {
        // Write highest = 7q + r. Then 9(highest + 1) = 64q + (9r + 9 - q).
        // For q in 0..=7 and r in 0..=6 the remainder is 2..=63, so a
        // six-bit shift recovers q without division (as in Prost).
        1 + ((highest * 9 + 9) >> 6) as usize
    }
}

/// Get the length of a `vint64` from the first byte.
///
/// NOTE: The returned value is inclusive of the first byte itself.
#[inline]
pub const fn decoded_len(byte: u8) -> usize {
    byte.trailing_zeros() as usize + 1
}

/// Encode an unsigned 64-bit integer as `vint64`.
#[inline]
pub fn encode(value: u64) -> VInt64 {
    let mut bytes = [0u8; MAX_BYTES];
    let length = encoded_len(value);

    // Above 56 bits, escape with a zero byte and store all 64 bits verbatim.
    if length == 9 {
        // length byte is zero in this case
        bytes[1..].copy_from_slice(&value.to_le_bytes());
    } else {
        // Shift the payload above the marker and its length - 1 low zeros.
        let encoded = (value << 1 | 1) << (length as u64 - 1);
        bytes[..8].copy_from_slice(&encoded.to_le_bytes());
    }

    VInt64 {
        bytes,
        length: length as u8,
    }
}

/// Decode a `vint64`-encoded unsigned 64-bit integer.
///
/// Accepts a mutable reference to a slice containing the `vint64`.
/// Upon success, the reference is updated to begin at the byte immediately
/// after the encoded `vint64`.
#[inline]
pub fn decode(input: &mut &[u8]) -> Result<u64, Error> {
    let (&first, rest) = input.split_first().ok_or(Error::Truncated)?;

    // A low marker bit leaves seven payload bits and no continuation.
    if first & 1 != 0 {
        *input = rest;
        return Ok(u64::from(first >> 1));
    }

    // The escape prefix consumes one byte before an unshifted word.
    if first == 0 {
        let (word, tail) = rest.split_first_chunk::<8>().ok_or(Error::Truncated)?;
        let value = u64::from_le_bytes(*word);
        if value < 1 << 56 {
            return Err(Error::LeadingZeroes);
        }
        *input = tail;
        return Ok(value);
    }

    let length = decoded_len(first);
    let (field, tail) = input.split_at_checked(length).ok_or(Error::Truncated)?;
    let result = if let Some(word) = input.first_chunk::<8>() {
        // Load once, masking away bytes from the following field. Of the
        // low 8 * length bits, the lowest length bits form the prefix.
        let mask = u64::MAX >> (8 * (8 - length));
        (u64::from_le_bytes(*word) & mask) >> length
    } else {
        // At the end of a slice only the field itself is guaranteed readable.
        let mut word = [0; 8];
        word[..length].copy_from_slice(field);
        u64::from_le_bytes(word) >> length
    };

    // Reject values that fit in one fewer byte before committing the cursor.
    if result < 1 << (7 * (length - 1)) {
        return Err(Error::LeadingZeroes);
    }
    *input = tail;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{decode, encode, signed};
    use proptest::{num::u64::ANY, prelude::*};
    #[test]
    fn reject_noncanonical_and_truncated_without_advancing() {
        for width in 2..=9 {
            let mut bytes = [0u8; 9];
            bytes[0] = (1u16 << (width - 1)) as u8;
            for end in 0..width {
                let mut input = &bytes[..end];
                assert!(matches!(decode(&mut input), Err(super::Error::Truncated)));
                assert_eq!(input, &bytes[..end]);
            }
            let mut input = bytes.as_slice();
            assert!(matches!(
                decode(&mut input),
                Err(super::Error::LeadingZeroes)
            ));
            assert_eq!(input, bytes);
        }
    }

    #[test]
    fn encode_zero() {
        assert_eq!(encode(0).as_ref(), &[1]);
    }

    #[test]
    fn encode_bit_pattern_examples() {
        assert_eq!(encode(0x0f0f).as_ref(), &[0x3e, 0x3c]);
        assert_eq!(encode(0x0f0f_f0f0).as_ref(), &[0x08, 0x0f, 0xff, 0xf0]);
        assert_eq!(
            encode(0x0f0f_f0f0_0f0f).as_ref(),
            &[0xc0, 0x87, 0x07, 0x78, 0xf8, 0x87, 0x07]
        );
        assert_eq!(
            encode(0x0f0f_f0f0_0f0f_f0f0).as_ref(),
            &[0x00, 0xf0, 0xf0, 0x0f, 0x0f, 0xf0, 0xf0, 0x0f, 0x0f]
        );
    }

    #[test]
    fn encode_maxint() {
        assert_eq!(
            encode(u64::MAX).as_ref(),
            &[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
    }

    #[test]
    fn encode_signed_values() {
        assert_eq!(
            signed::encode(0x0f0f_f0f0).as_ref(),
            &[0x10, 0x3c, 0xfc, 0xc3, 0x03]
        );

        assert_eq!(
            signed::encode(-0x0f0f_f0f0).as_ref(),
            &[0xf0, 0x3b, 0xfc, 0xc3, 0x03]
        );
    }

    #[test]
    fn decode_zero() {
        let mut slice = [1].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0);
    }

    #[test]
    fn decode_bit_pattern_examples() {
        let mut slice = [0x3e, 0x3c].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0x0f0f);
        assert!(slice.is_empty());

        let mut slice = [0x08, 0x0f, 0xff, 0xf0].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0x0f0f_f0f0);
        assert!(slice.is_empty());

        let mut slice = [0xc0, 0x87, 0x07, 0x78, 0xf8, 0x87, 0x07].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0x0f0f_f0f0_0f0f);
        assert!(slice.is_empty());

        let mut slice = [0x00, 0xf0, 0xf0, 0x0f, 0x0f, 0xf0, 0xf0, 0x0f, 0x0f].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0x0f0f_f0f0_0f0f_f0f0);
        assert!(slice.is_empty());
    }

    #[test]
    fn decode_maxint() {
        let mut slice = [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), u64::MAX);
        assert!(slice.is_empty());
    }

    #[test]
    fn decode_with_trailing_data() {
        let mut slice = [0x3e, 0x3c, 0xde, 0xad, 0xbe, 0xef].as_ref();
        assert_eq!(decode(&mut slice).unwrap(), 0x0f0f);
        assert_eq!(slice, &[0xde, 0xad, 0xbe, 0xef]);
    }

    #[test]
    fn decode_truncated() {
        let mut slice = [0].as_ref();
        assert!(decode(&mut slice).is_err());

        let mut slice = [0x08, 0x0f, 0xff].as_ref();
        assert!(decode(&mut slice).is_err());
    }

    #[test]
    fn decode_trailing_zeroes() {
        let mut slice = [0x08, 0x00, 0x00, 0x00].as_ref();
        assert!(decode(&mut slice).is_err());
    }

    #[test]
    fn decode_signed_values() {
        let mut slice = [0x10, 0x3c, 0xfc, 0xc3, 0x03].as_ref();
        assert_eq!(signed::decode(&mut slice).unwrap(), 0x0f0f_f0f0);

        let mut slice = [0xf0, 0x3b, 0xfc, 0xc3, 0x03].as_ref();
        assert_eq!(signed::decode(&mut slice).unwrap(), -0x0f0f_f0f0);
    }

    proptest! {
        /// Ensure `vint64` values successfully round-trip
        #[test]
        fn roundtrip(n in ANY) {
            let encoded = encode(n);
            let decoded = decode(&mut encoded.as_ref()).unwrap();
            assert_eq!(n, decoded);
        }
    }
}

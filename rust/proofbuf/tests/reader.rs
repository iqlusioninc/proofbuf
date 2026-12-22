//! Reader and scope invariants exercised through the public API.
#![cfg(feature = "sha2")]

use proofbuf::{
    Decoder, Encoder, Error, Reader,
    decoder::{Decode, DecodeRef, DecodeSeq, sequence::Iter},
    error::Kind,
    field::WireType,
    vint64,
};

/// A forward-only reader with a chunk boundary anywhere in the input.
/// It supports neither seeking nor cloning and rejects empty read requests.
struct Split<'i> {
    first: &'i [u8],
    second: &'i [u8],
}

impl<'i> Split<'i> {
    fn new(bytes: &'i [u8], at: usize) -> Self {
        let (first, second) = bytes.split_at(at);
        Self { first, second }
    }
}

impl Reader for Split<'_> {
    fn read<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], Error> {
        assert!(!out.is_empty());
        let n = self.first.len().min(out.len());
        self.first.read(&mut out[..n])?;
        self.second.read(&mut out[n..])?;
        Ok(out)
    }

    fn remaining_len(&self) -> usize {
        self.first.len() + self.second.len()
    }
}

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
            // A two-byte tag exercises split headers as well as split values.
            let mut buf = [0; 16];
            let mut encoder = Encoder::new(&mut buf);
            encoder.uint64(42, false, value).unwrap();
            encoder.sint64(43, false, -42).unwrap();
            let bytes = encoder.finish();
            assert_eq!(bytes.len(), width + 5);
            for split in 0..=bytes.len() {
                let mut decoder = Split::new(bytes, split).into_decoder();
                assert_eq!(decoder.peek_tag().unwrap(), 42);
                assert_eq!(decoder.peek_tag().unwrap(), 42);
                assert_eq!(decoder.position(), 2);
                let number: u64 = decoder.decode(42).unwrap();
                assert_eq!(number, value);
                let signed: i64 = decoder.decode(43).unwrap();
                assert_eq!(signed, -42);
                assert_eq!(decoder.position(), bytes.len());
                decoder.finish(()).unwrap();
            }
        }
    }
}

#[test]
fn peeked_header_is_unfinished() {
    let mut decoder = Decoder::from_bytes(&[1]);
    assert_eq!(decoder.peek_tag().unwrap(), 0);
    assert_eq!(decoder.remaining_len(), 0);
    assert_eq!(
        decoder.ensure_finished().unwrap_err().kind(),
        Kind::TrailingData
    );
    let value: bool = decoder.decode(0).unwrap();
    assert!(!decoder.finish(value).unwrap());
}

#[test]
fn borrowed_and_streamed_fields_have_the_same_digest() {
    let mut buf = [0; 32];
    let mut encoder = Encoder::new(&mut buf);
    encoder.bytes(2, false, b"bytes").unwrap();
    encoder.string(4, false, "baz").unwrap();
    let input = encoder.finish();

    let mut decoder = Decoder::from_bytes(input);
    let bytes: &[u8] = decoder.decode_ref(2).unwrap();
    let string: &str = decoder.decode_ref(4).unwrap();
    let mut expected = [0; 32];
    decoder.fill_digest(&mut expected).unwrap();
    decoder.finish(()).unwrap();
    assert!(core::ptr::eq(bytes, &input[2..7]));
    assert!(core::ptr::eq(string.as_bytes(), &input[9..]));

    for split in 0..=input.len() {
        let mut decoder = Decoder::new(Split::new(input, split));
        assert_eq!(decoder.read_bytes(2, &mut [0; 8]).unwrap(), bytes);
        assert_eq!(decoder.read_string(4, &mut [0; 3]).unwrap(), string);
        let mut actual = [0; 32];
        decoder.fill_digest(&mut actual).unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn empty_payloads_do_not_read_the_next_header() {
    let mut decoder = Split::new(&[9, 1, 43, 1, 67], 2).into_decoder();
    assert!(decoder.read_bytes(0, &mut []).unwrap().is_empty());
    assert!(decoder.read_string(1, &mut []).unwrap().is_empty());
    let value: bool = decoder.decode(2).unwrap();
    assert!(decoder.finish(value).unwrap());
}

#[test]
fn out_of_order_and_repeated_tags_fail() {
    for header in [5, 37] {
        let bytes = [37, 85, header, 1];
        let mut decoder = Decoder::from_bytes(&bytes);
        let _: u64 = decoder.decode(1).unwrap();
        let result: Result<u64, _> = decoder.decode(0);
        assert_eq!(
            result.unwrap_err().kind(),
            Kind::Order {
                tag: u64::from(header >> 5)
            }
        );
        assert_eq!(decoder.finish(()).unwrap_err().kind(), Kind::Failed);
    }
}

#[test]
fn malformed_integers_poison_the_decoder() {
    for bytes in [&[2, 0][..], &[5, 2, 0], &[5, 0], &[0], &[]] {
        let mut decoder = Decoder::from_bytes(bytes);
        let result: Result<u64, _> = decoder.decode(0);
        assert!(result.is_err());
        assert_eq!(decoder.peek_tag().unwrap_err().kind(), Kind::Failed);
        assert_eq!(
            decoder.fill_digest(&mut [0; 32]).unwrap_err().kind(),
            Kind::Failed
        );
    }
}

#[test]
fn bad_strings_and_short_output_are_rejected() {
    for bytes in [&[11, 3, 255][..], &[11, 5, 0xc3, 0xa9]] {
        let mut decoder = Decoder::from_bytes(bytes);
        let result: Result<&str, _> = decoder.decode_ref(0);
        assert!(result.is_err());
        assert!(
            Decoder::from_bytes(bytes)
                .read_string(0, &mut [0; 2])
                .is_err()
        );
    }
    let mut decoder = Decoder::from_bytes(&[9, 5, 1, 2]);
    assert_eq!(
        decoder.read_bytes(0, &mut [0; 1]).unwrap_err().kind(),
        Kind::Length
    );
    assert_eq!(decoder.position(), 2);
    assert!(decoder.ensure_finished().is_err());
}

#[test]
fn nested_read_cannot_consume_a_sibling() {
    // The child contains a uint64 header without its value. The parent
    // still has an entire field, which must be left untouched.
    let bytes = [13, 3, 5, 37, 85];
    let mut reader = Split::new(&bytes, 2);
    let mut decoder = Decoder::new(&mut reader);
    let result: Result<u64, _> = decoder.read_nested(0, |d| d.decode(0));
    let error = result.unwrap_err();
    assert_eq!(error.kind(), Kind::Length);
    assert_eq!(error.position(), Some(3));
    assert_eq!(decoder.remaining_len(), 2);
    assert_eq!(decoder.finish(()).unwrap_err().kind(), Kind::Failed);
    assert_eq!(reader.remaining_len(), 2);
}

#[test]
fn nested_borrow_stays_inside_the_child() {
    let mut decoder = Decoder::from_bytes(&[13, 5, 9, 5, 37, 85]);
    let result: Result<&[u8], _> = decoder.read_nested(0, |d| d.decode_ref(0));
    assert_eq!(
        result.unwrap_err().kind(),
        Kind::Truncated {
            remaining: 2,
            wire_type: WireType::Bytes
        }
    );
    assert_eq!(decoder.remaining_len(), 2);
}

#[test]
fn incomplete_child_restores_outer_bounds() {
    let mut decoder = Decoder::from_bytes(&[13, 5, 5, 85, 37, 85]);
    let err = decoder
        .read_nested(0, |d| {
            assert_eq!(d.remaining_len(), 2);
            Ok(())
        })
        .unwrap_err();
    assert_eq!(err.kind(), Kind::TrailingData);
    assert_eq!(decoder.remaining_len(), 4);
    assert_eq!(decoder.peek_tag().unwrap_err().kind(), Kind::Failed);
}

#[test]
fn unwinding_restores_outer_bounds() {
    let mut decoder = Decoder::from_bytes(&[13, 1, 37, 85]);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        decoder.read_nested::<()>(0, |_| panic!("abandoned child"))
    }));
    assert!(result.is_err());
    assert_eq!(decoder.remaining_len(), 2);
    assert_eq!(decoder.ensure_finished().unwrap_err().kind(), Kind::Failed);
}

#[test]
fn nesting_limit_includes_root() {
    fn visit(d: &mut Decoder<impl Reader>) -> Result<(), Error> {
        if !d.is_finished() {
            d.read_nested(0, |d| visit(d))?;
        }
        Ok(())
    }
    let mut bytes = Vec::new();
    for depth in 1..=17 {
        let mut decoder = Decoder::from_bytes(&bytes);
        let result = visit(&mut decoder);
        if depth <= 16 {
            result.unwrap();
            decoder.finish(()).unwrap();
        } else {
            assert_eq!(result.unwrap_err().kind(), Kind::NestingDepth);
        }
        let len = vint64::encode(bytes.len() as u64);
        bytes.splice(0..0, [13].into_iter().chain(len.as_ref().iter().copied()));
    }
}

#[test]
fn integer_sequences_end_at_their_own_boundary() {
    let mut decoder = Decoder::from_bytes(&[15, 101, 3, 5, 7, 47, 103, 3, 7, 11, 69, 85]);
    let unsigned: Iter<'_, u64, _, _> = decoder.decode_seq(0).unwrap();
    assert_eq!(unsigned.collect::<Result<Vec<_>, _>>().unwrap(), [1, 2, 3]);
    let signed: Iter<'_, i64, _, _> = decoder.decode_seq(1).unwrap();
    assert_eq!(signed.collect::<Result<Vec<_>, _>>().unwrap(), [-1, -2, -3]);
    let value: u64 = decoder.decode(2).unwrap();
    assert_eq!(decoder.finish(value).unwrap(), 42);
}

#[test]
fn borrowed_sequences_include_empty_elements() {
    let mut decoder = Decoder::from_bytes(&[15, 137, 3, 97, 1, 1, 47, 139, 1, 5, 98, 99]);
    let bytes: Iter<'_, &[u8], _, _> = decoder.decode_seq(0).unwrap();
    assert_eq!(
        bytes.collect::<Result<Vec<_>, _>>().unwrap(),
        [b"a".as_slice(), b"", b""]
    );
    let strings: Iter<'_, &str, _, _> = decoder.decode_seq(1).unwrap();
    assert_eq!(strings.collect::<Result<Vec<_>, _>>().unwrap(), ["", "bc"]);
    decoder.finish(()).unwrap();
}

#[test]
fn sequence_failure_is_reported_once() {
    let mut decoder = Decoder::from_bytes(&[15, 37, 2, 37, 85]);
    let mut items: Iter<'_, u64, _, _> = decoder.decode_seq(0).unwrap();
    assert_eq!(items.next().unwrap().unwrap_err().kind(), Kind::Length);
    assert!(items.next().is_none());
    drop(items);
    assert_eq!(decoder.remaining_len(), 2);
    assert_eq!(decoder.finish(()).unwrap_err().kind(), Kind::Failed);
}

#[test]
fn dropping_a_partial_sequence_prevents_finalization() {
    let mut decoder = Decoder::from_bytes(&[15, 69, 3, 5]);
    let mut items: Iter<'_, u64, _, _> = decoder.decode_seq(0).unwrap();
    assert_eq!(items.next().unwrap().unwrap(), 1);
    drop(items);
    assert_eq!(
        decoder.fill_digest(&mut [0; 32]).unwrap_err().kind(),
        Kind::Failed
    );
}

#[test]
fn last_item_commits_without_an_extra_poll() {
    let mut decoder = Decoder::from_bytes(&[15, 37, 3]);
    let mut items: Iter<'_, u64, _, _> = decoder.decode_seq(0).unwrap();
    assert_eq!(items.next().unwrap().unwrap(), 1);
    drop(items);
    decoder.fill_digest(&mut [0; 32]).unwrap();
}

#[cfg(feature = "std")]
#[test]
fn short_io_read_invalidates_decoder() {
    let reader = proofbuf::reader::IoReader::new(&[9, 5, 42][..], 4);
    let mut decoder = reader.into_decoder();
    let err = decoder.read_bytes(0, &mut [0; 2]).unwrap_err();
    assert_eq!(err.kind(), Kind::Io(std::io::ErrorKind::UnexpectedEof));
    assert_eq!(decoder.ensure_finished().unwrap_err().kind(), Kind::Failed);
}

#[cfg(feature = "proofbuf_derive")]
mod nested {
    use super::Split;
    use proofbuf::{Decoder, Message, Sha256Digest};

    #[derive(Message, Debug, PartialEq)]
    struct Inner {
        #[field(tag = 42, wire_type = "uint64")]
        id: u64,
        #[digest(alg = "sha256")]
        digest: Option<Sha256Digest>,
    }

    #[derive(Message, Debug, PartialEq)]
    struct Envelope {
        #[field(tag = 1, wire_type = "message")]
        inner: Inner,
        #[field(tag = 2, wire_type = "sint64")]
        balance: i64,
        #[digest(alg = "sha256")]
        digest: Option<Sha256Digest>,
    }

    #[test]
    fn nested_hashes_match_the_original_decoder_at_every_split() {
        // Wire bytes and both digest values captured before the reader refactor.
        let bytes = [
            45, 23, 138, 10, 0, 255, 255, 255, 255, 255, 255, 255, 255, 71, 167,
        ];
        let expected = Envelope {
            inner: Inner {
                id: u64::MAX,
                digest: Some([
                    254, 249, 58, 138, 37, 119, 243, 3, 65, 146, 138, 236, 117, 93, 73, 76, 224, 2,
                    127, 105, 150, 38, 129, 39, 77, 225, 135, 178, 176, 188, 48, 64,
                ]),
            },
            balance: -42,
            digest: Some([
                12, 82, 187, 194, 253, 201, 101, 128, 243, 107, 99, 14, 132, 196, 140, 7, 131, 20,
                44, 119, 126, 118, 119, 251, 108, 199, 1, 35, 114, 129, 239, 240,
            ]),
        };
        assert_eq!(expected.encode(&mut [0; 32]).unwrap(), bytes);
        for split in 0..=bytes.len() {
            let mut decoder = Decoder::new(Split::new(&bytes, split));
            assert_eq!(Envelope::decode(&mut decoder).unwrap(), expected);
            let mut digest = [0; 32];
            decoder.fill_digest(&mut digest).unwrap();
            assert_eq!(Some(digest), expected.digest);
        }
        for end in 0..bytes.len() {
            assert!(Envelope::from_bytes(&bytes[..end]).is_err());
        }
    }
}

#[test]
fn swallowed_child_error_still_fails() {
    let mut decoder = Decoder::from_bytes(&[13, 3, 5]);
    let err = decoder
        .read_nested(0, |d| {
            let value: Result<u64, _> = d.decode(0);
            assert!(value.is_err());
            Ok(())
        })
        .unwrap_err();
    assert_eq!(err.kind(), Kind::Failed);
    assert!(decoder.ensure_finished().is_err());
}

#[test]
fn length_overflow_does_not_read_a_payload() {
    let bytes = [9, 0, 255, 255, 255, 255, 255, 255, 255, 255, 42];
    let mut decoder = Decoder::from_bytes(&bytes);
    assert!(decoder.read_bytes(0, &mut [0; 16]).is_err());
    assert_eq!(decoder.remaining_len(), 1);
}

#[test]
fn explicit_digest_algorithm() {
    let mut decoder = proofbuf::decoder::Decoder::<_, sha2::Sha512>::from_bytes(&[5, 85]);
    let n: u64 = decoder.decode(0).unwrap();
    assert_eq!(n, 42);
    decoder.fill_digest(&mut [0; 64]).unwrap();
    assert_eq!(
        decoder.fill_digest(&mut [0; 32]).unwrap_err().kind(),
        Kind::Hashing
    );
}

#[cfg(feature = "alloc")]
#[test]
fn owned_fields_from_a_stream() {
    let mut decoder = Split::new(&[9, 5, 1, 2, 43, 5, 97, 98], 3).into_decoder();
    let bytes: Vec<u8> = decoder.decode(0).unwrap();
    let string: String = decoder.decode(1).unwrap();
    assert_eq!(bytes, [1, 2]);
    assert_eq!(decoder.finish(string).unwrap(), "ab");
}

#[cfg(all(feature = "uuid", feature = "tai64"))]
#[test]
fn builtins_from_a_stream() {
    use proofbuf::{
        Message,
        builtins::{Timestamp, Uuid},
    };
    fn round_trip<T: Message + PartialEq + core::fmt::Debug>(value: T) {
        let mut buf = [0; 64];
        let bytes = value.encode(&mut buf).unwrap();
        let mut decoder = Decoder::new(Split::new(bytes, bytes.len() / 2));
        assert_eq!(T::decode(&mut decoder).unwrap(), value);
        decoder.finish(()).unwrap();
    }
    round_trip(Uuid::from_bytes([42; 16]));
    round_trip(Timestamp::UNIX_EPOCH);
}

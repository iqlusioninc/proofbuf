//! Integration tests for `proofbuf_derive`

use heapless::Vec;
use proofbuf::{Decoder, Message};

/// Buffer type.
///
/// Using `heapless::Vec` lets us test on `no_std`.
type Buffer = Vec<u8, 1024>;

/// Create a new buffer for encoding tests
pub fn new_buffer() -> Buffer {
    let mut vec = Vec::new();
    vec.extend_from_slice(&[0u8; 1024]).unwrap();
    vec
}

#[derive(Message, Debug, Eq, PartialEq)]
pub struct EmptyStruct {}

#[derive(Message, Debug, Eq, PartialEq)]
pub enum ExampleEnum {
    #[field(tag = 0, wire_type = "bytes", size = 32)]
    BytesVariant([u8; 32]),

    #[field(tag = 1, wire_type = "message")]
    MessageVariant(EmptyStruct),
}

impl Default for ExampleEnum {
    fn default() -> Self {
        Self::BytesVariant([
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26, 27, 28, 29, 30, 31,
        ])
    }
}

#[test]
fn enum_round_trip() {
    let example = ExampleEnum::default();

    let mut encoded_buf = new_buffer();
    let encoded_len = example.encode(&mut encoded_buf).unwrap().len();
    encoded_buf.truncate(encoded_len);

    let mut decoder = Decoder::from_bytes(&encoded_buf);
    let decoded = ExampleEnum::decode(&mut decoder).unwrap();

    assert_eq!(example, decoded);
}

#[derive(Message, Debug, Eq, PartialEq)]
pub struct ExampleStruct {
    #[field(tag = 0, wire_type = "uint64", critical = true)]
    pub uint64_field: u64,

    #[field(tag = 1, wire_type = "sint64", critical = true)]
    pub sint64_field: i64,

    #[field(tag = 2, wire_type = "sequence", critical = true, max = 8)]
    pub msg_sequence_field: heapless::Vec<ExampleEnum, 8>,

    #[digest(alg = "sha256")]
    pub digest: Option<proofbuf::Sha256Digest>,
}

impl Default for ExampleStruct {
    fn default() -> Self {
        let mut msg_sequence_field = heapless::Vec::new();

        for _ in 0..3 {
            msg_sequence_field.push(ExampleEnum::default()).unwrap();
        }

        Self {
            uint64_field: 42,
            sint64_field: -42,
            msg_sequence_field,
            digest: None,
        }
    }
}

#[test]
fn struct_round_trip() {
    let mut example = ExampleStruct::default();

    let mut encoded_buf = new_buffer();
    let encoded_len = example.encode(&mut encoded_buf).unwrap().len();
    encoded_buf.truncate(encoded_len);

    let mut decoder = Decoder::from_bytes(&encoded_buf);
    let decoded = ExampleStruct::decode(&mut decoder).unwrap();

    // Expected digest
    example.digest = Some([
        184, 86, 174, 227, 32, 40, 78, 107, 138, 228, 168, 208, 186, 189, 128, 164, 210, 15, 126,
        220, 90, 4, 255, 19, 230, 230, 211, 218, 188, 104, 230, 87,
    ]);

    assert_eq!(example, decoded);
}

#[test]
fn reject_trailing_bytes() {
    let mut decoder = Decoder::from_bytes(&[1]);
    let err = EmptyStruct::decode(&mut decoder).unwrap_err();
    assert_eq!(err.kind(), proofbuf::error::Kind::TrailingData);
    assert!(decoder.ensure_finished().is_err());

    // An empty variant must also consume its complete nested body.
    assert!(ExampleEnum::from_bytes(&[45, 3, 1]).is_err());
    assert!(ExampleEnum::from_bytes(&[45, 1, 1]).is_err());
    assert_eq!(
        ExampleEnum::from_bytes(&[45, 1]).unwrap(),
        ExampleEnum::MessageVariant(EmptyStruct {})
    );
}

#[test]
fn empty_and_nested_sequences() {
    #[derive(Message, Debug, Eq, PartialEq)]
    struct Batch {
        #[field(tag = 0, wire_type = "sequence")]
        messages: Vec<ExampleStruct, 2>,
    }

    let mut messages = Vec::new();
    messages
        .push(ExampleStruct {
            msg_sequence_field: Vec::new(),
            ..ExampleStruct::default()
        })
        .unwrap();
    messages.push(ExampleStruct::default()).unwrap();
    let batch = Batch { messages };
    let mut buf = new_buffer();
    let bytes = batch.encode(&mut buf).unwrap();
    let decoded = Batch::from_bytes(bytes).unwrap();
    assert!(decoded.messages[0].msg_sequence_field.is_empty());
    assert_eq!(
        decoded.messages[1].msg_sequence_field,
        batch.messages[1].msg_sequence_field
    );
    assert!(decoded.messages[0].digest.is_some());
    assert_ne!(decoded.messages[0].digest, decoded.messages[1].digest);
}

#[test]
fn fixed_and_bounded_storage() {
    #[derive(Message, Debug, Eq, PartialEq)]
    struct Record {
        #[field(tag = 0, wire_type = "bool")]
        active: bool,
        #[field(tag = 1, wire_type = "bytes")]
        id: [u8; 4],
        #[field(tag = 2, wire_type = "bytes")]
        data: Vec<u8, 3>,
        #[field(tag = 3, wire_type = "string")]
        name: heapless::String<8>,
    }

    let mut buf = [0; 32];
    for active in [false, true] {
        let record = Record {
            active,
            id: [1, 2, 3, 4],
            data: Vec::from_slice(b"abc").unwrap(),
            name: heapless::String::try_from("test").unwrap(),
        };
        let bytes = record.encode(&mut buf).unwrap();
        assert_eq!(bytes.len(), record.encoded_len());
        assert_eq!(Record::from_bytes(bytes).unwrap(), record);
    }
    assert!(ExampleEnum::from_bytes(&[9, 3, 42]).is_err());
}

#[cfg(feature = "std")]
#[test]
fn enum_sequence_from_short_reads() {
    use proofbuf::reader::IoReader;
    use std::io::Read;

    let mut buf = new_buffer();
    let bytes = ExampleStruct::default().encode(&mut buf).unwrap();
    let expected = ExampleStruct::from_bytes(bytes).unwrap();
    for split in 0..=bytes.len() {
        let (left, right) = bytes.split_at(split);
        let reader = IoReader::new(left.chain(right), bytes.len());
        let mut decoder = Decoder::new(reader);
        assert_eq!(ExampleStruct::decode(&mut decoder).unwrap(), expected);
        decoder.finish(()).unwrap();
    }
}

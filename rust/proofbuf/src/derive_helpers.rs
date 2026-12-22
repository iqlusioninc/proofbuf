//! Helper functions called from custom derive output

use crate::{
    Reader,
    decoder::sequence,
    decoder::{DecodeSeq, Decoder},
    encoder::Encoder,
    error::{self, Error},
    field::{Tag, WireType},
    message::{Element, Message},
    vint64,
};
use digest::Digest;

/// Decode a sequence of messages
// TODO(tarcieri): support other sequence types
pub fn decode_message_seq<T, const N: usize, D>(
    decoder: &mut Decoder<impl Reader, D>,
    tag: Tag,
) -> Result<heapless::Vec<T, N>, Error>
where
    T: Message,
    D: Digest,
{
    let mut result = heapless::Vec::new();
    let seq_iter: sequence::Iter<'_, T, _, D> = decoder.decode_seq(tag)?;

    for elem in seq_iter {
        result.push(elem?).map_err(|_| error::Kind::Decode {
            element: Element::Value,
            wire_type: WireType::Sequence,
        })?
    }

    Ok(result)
}

/// Encode a sequence of messages
pub fn encode_message_seq<T>(
    encoder: &mut Encoder<'_>,
    tag: Tag,
    critical: bool,
    seq: &[T],
) -> Result<(), Error>
where
    T: Message,
{
    let body_len: usize = seq
        .iter()
        .map(|msg| {
            // compute length with additional length prefix
            let encoded_len = msg.encoded_len();
            vint64::encoded_len(encoded_len as u64)
                .checked_add(encoded_len)
                .unwrap()
        })
        .sum();

    encoder.message_seq(
        tag,
        critical,
        body_len,
        seq.iter().map(|elem| elem as &dyn Message),
    )
}

/// Unknown tag in enum
pub fn unknown_tag(tag: Tag) -> Error {
    error::Kind::FieldHeader {
        tag: Some(tag),
        wire_type: None,
    }
    .into()
}

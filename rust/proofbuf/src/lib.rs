//! Like Protocol Buffers, but for signed data.
//!
//! This experimental format lets a decoder hash structured data as it reads it.
//! An application can sign or verify the resulting digest. See the
//! [draft specification] for the wire format and the ValueHash algorithm.
//!
//! The [`Message` trait](trait@Message) provides encoding and decoding.
//! The default `proofbuf_derive` feature lets you derive it for structs and
//! enums. With `sha2`, a final `#[digest(alg = "sha256")]` field receives the
//! computed digest when decoding. The encoder omits this field.
//!
//! ```
//! # #[cfg(all(feature = "proofbuf_derive", feature = "sha2"))]
//! # {
//! use proofbuf::{Decoder, Message as _, Sha256Digest};
//!
//! #[derive(proofbuf::Message)]
//! struct Receipt {
//!     #[field(tag = 0, wire_type = "uint64", critical = true)]
//!     serial: u64,
//!     #[digest(alg = "sha256")]
//!     digest: Option<Sha256Digest>,
//! }
//!
//! let receipt = Receipt { serial: 42, digest: None };
//! let mut buffer = [0; 32];
//! let bytes = receipt.encode(&mut buffer)?;
//! let mut decoder = Decoder::from_bytes(bytes);
//! let decoded = Receipt::decode(&mut decoder)?;
//! assert_eq!(decoded.serial, 42);
//! assert!(decoded.digest.is_some());
//! # }
//! # Ok::<(), proofbuf::Error>(())
//! ```
//!
//! [`Reader`] supplies bytes. The [decoder](decoder::Decoder) owns the reader,
//! enforces message boundaries, and computes each nested digest. Use
//! [`DecodeRef`](decoder::DecodeRef) to borrow from slices. With `std`,
//! `reader::IoReader` adapts a known-length frame from `std::io::Read`.
//!
//! Disable default features for `no_std`. Enable `sha2` and `proofbuf_derive`
//! to use the example above without a heap. The `builtins` feature adds
//! `builtins::Timestamp` (International Atomic Time) and `builtins::Uuid`.
//!
//! [draft specification]: https://github.com/iqlusioninc/proofbuf/blob/main/spec/draft-proofbuf-spec.md

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs, rust_2018_idioms, unused_qualifications)]

#[cfg(feature = "alloc")]
#[macro_use]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(any(feature = "tai64", feature = "uuid"))]
pub mod builtins;
pub mod decoder;
pub mod encoder;
pub mod error;
pub mod field;
pub mod message;
pub mod reader;
mod string;
mod valuehash;

#[cfg(feature = "proofbuf_derive")]
pub mod derive_helpers;

// Re-export the `digest` crate
pub use digest;

pub mod vint64;

pub use crate::{encoder::Encoder, error::Error, message::Message, reader::Reader};

/// Proofbuf decoder with the default SHA-256 hash
#[cfg(feature = "sha2")]
#[cfg_attr(docsrs, doc(cfg(feature = "sha2")))]
pub type Decoder<R> = decoder::Decoder<R, sha2::Sha256>;

/// SHA-256 digests
#[cfg(feature = "sha2")]
#[cfg_attr(docsrs, doc(cfg(feature = "sha2")))]
pub type Sha256Digest = [u8; 32];

#[cfg(feature = "proofbuf_derive")]
#[cfg_attr(docsrs, doc(cfg(feature = "proofbuf_derive")))]
pub use proofbuf_derive::Message;

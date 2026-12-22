//! Derive the [`Message`](https://docs.rs/proofbuf/latest/proofbuf/message/trait.Message.html)
//! trait for Proofbuf structs and enums.
//!
//! # Development Notes
//!
//! To see code generated using these proc macros, install `cargo expand` and
//! with the nightly Rust compiler, run the following:
//!
//! ```text
//! $ cargo expand -p proofbuf --test derive
//! ```

#![crate_type = "proc-macro"]
#![forbid(unsafe_code)]
#![warn(rust_2018_idioms)]

mod digest;
mod field;
mod message;

use synstructure::decl_derive;

decl_derive!(
    [Message, attributes(digest, field)] =>
    /// Derive the [`Message`] trait for an `enum` or `struct`.
    ///
    /// When using this macro, every field in a `struct` or every variant of an
    /// `enum` must have one of the following attributes:
    ///
    /// - `#[field(...)]`: schema information for a field in a Proofbuf message.
    ///   For more information on the syntax, see the [`field::Attrs`] docs.
    /// - `#[digest(...)]`: (`struct` only) support for storing a computed
    ///   ValueHash digest inside of a `struct` containing message fields.
    ///   The `digest` field MUST be the last in the message. For more
    ///   information, see the [`digest::Attrs`] docs.
    ///
    /// See [`tests/derive.rs`] for usage examples.
    ///
    /// [`Message`]: https://docs.rs/proofbuf/latest/proofbuf/message/trait.Message.html
    /// [`field::Attrs`]: https://docs.rs/proofbuf_derive/latest/proofbuf_derive/field/struct.Attrs.html
    /// [`digest::Attrs`]: https://docs.rs/proofbuf_derive/latest/proofbuf_derive/digest/struct.Attrs.html
    /// [`tests/derive.rs`]: https://github.com/iqlusioninc/proofbuf/blob/main/rust/proofbuf/tests/derive.rs
    message::derive
);

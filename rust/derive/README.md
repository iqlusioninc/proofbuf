# proofbuf_derive

This crate implements the `Message` derive macro for [Proofbuf], an
experimental binary format for signed data. The macro generates encoding
and decoding code for Rust structs and enums.

Add `proofbuf` to your dependencies and use `#[derive(proofbuf::Message)]`.
The default `proofbuf_derive` feature re-exports this macro.

[Proofbuf]: https://docs.rs/proofbuf/

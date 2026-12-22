# <img src="img/proofbuf.svg" alt="Proofbuf" width="528">

**Like Protocol Buffers, but for signed data.**

[![Crate][crate-image]][crate-link]
[![Documentation][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Apache 2.0 licensed][license-image]][license-link]

Proofbuf is an experimental binary format for structured data. Its Rust
decoder can hash a message as it reads it, combining the hashes of individual
fields into a single digest. Applications can sign that digest.

[Rust implementation](rust/proofbuf/) | [Draft specification](spec/draft-proofbuf-spec.md) | [Test vectors](vectors/)

## Rationale (a.k.a. "[Oh no! Not another serialization format!][ohno]")

> If you look at another engineer's work and think, "That's dumb. Why don't you just..."
> Take a breath. Find out why the problem is hard. _[Adrienne Porter Felt][apf]_

*[Obligatory xkcd]*

Imagine adding a field to a signed credential. An older reader needs to
verify the signature even if it cannot interpret the new field. With
[Protocol Buffers], a length-delimited field could hold bytes, text, a
nested message, or packed values. The [wire type alone][protobuf limitations]
cannot tell the reader which it is.

Proofbuf gives each of those types its own wire representation. The goal
is for readers with different versions of a schema to compute the same
message hash, including fields they do not recognize. A sender can also
mark a field as critical when a reader must understand it.

This makes credentials, transparency logs, and blockchains interesting
applications. For example, an RPC service could use [Protocol Buffers] or
[Cap'n Proto] for its calls and Proofbuf for the signed credentials it
receives.

Proofbuf's data model corresponds to a subset of [TJSON]. The design
aims to preserve the same digest across both encodings.

## Comparison with other serialization formats

This table compares the draft design with other formats.

| Name          | Schemas         | Self-Describing  | Integers        | Authentication     | Standardization |
|---------------|-----------------|------------------|-----------------|--------------------|-----------------|
| **Proofbuf**  | :green_heart:†  | :green_heart:    | [vint64]        | Structured Hashing | None            |
| [ASN.1 DER]   | :broken_heart:  | :yellow_heart:   | Fixed-Width     | Canonicalization   | ITU/IETF        |
| [Cap'n Proto] | :green_heart:   | :green_heart:    | Fixed-Width     | Canonicalization   | None            |
| [CBOR]        | :broken_heart:  | :green_heart:    | Fixed-Width     | Canonicalization   | IETF            |
| [csexp]       | :broken_heart:  | :green_heart:    | Fixed-Width     | Canonicalization   | IETF            |
| [MessagePack] | :broken_heart:  | :green_heart:    | Fixed-Width     | None               | None            |
| [Protobuf]    | :green_heart:   | :broken_heart:   | [LEB128]        | Canonicalization   | None            |
| [XDR]         | :green_heart:   | :broken_heart:   | Fixed-Width     | None               | IETF            |

*† The schema language is still in development.*

## Status

The format and the Rust API are experimental. The Rust implementation
supports encoding, decoding, and structured hashing for a subset of the
draft. It includes a `Message` derive macro for structs and enums.
Schema tooling and TJSON transcoding are unfinished. Expect changes to the
wire format, digest computation, and API.

## Copyright

Copyright © 2017-2026 Tony Arcieri

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    https://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you shall be licensed as above,
without any additional terms or conditions.

[//]: # (badges)

[crate-image]: https://img.shields.io/crates/v/proofbuf.svg
[crate-link]: https://crates.io/crates/proofbuf
[docs-image]: https://docs.rs/proofbuf/badge.svg
[docs-link]: https://docs.rs/proofbuf/
[build-image]: https://github.com/iqlusioninc/proofbuf/actions/workflows/rust.yml/badge.svg?branch=main
[build-link]: https://github.com/iqlusioninc/proofbuf/actions/workflows/rust.yml
[license-image]: https://img.shields.io/badge/license-Apache2.0-blue.svg
[license-link]: LICENSE

[//]: # (general links)

[ohno]: https://scottlocklin.wordpress.com/2017/04/02/please-stop-writing-new-serialization-protocols/
[apf]: https://twitter.com/__apf__/status/867751153026482177
[Obligatory xkcd]: https://xkcd.com/927/
[Protocol Buffers]: https://protobuf.dev/
[protobuf limitations]: https://protobuf.dev/programming-guides/encoding/#length-types
[TJSON]: https://github.com/tjson/tjson-spec
[vint64]: spec/draft-proofbuf-spec.md#64-bit-unsigned-variable-width-integers-vint64

[//]: # (comparison table links)

[ASN.1 DER]: https://www.itu.int/rec/T-REC-X.690-201508-I/en
[Cap'n Proto]: https://capnproto.org/
[CBOR]: https://www.rfc-editor.org/rfc/rfc8949.html
[csexp]: https://en.wikipedia.org/wiki/Canonical_S-expressions
[MessagePack]: https://msgpack.org/
[LEB128]: https://en.wikipedia.org/wiki/LEB128
[Protobuf]: https://protobuf.dev/
[XDR]: https://en.wikipedia.org/wiki/External_Data_Representation

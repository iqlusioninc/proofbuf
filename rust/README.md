# Proofbuf

[![Latest Version][crate-image]][crate-link] [![Docs][docs-image]][docs-link] [![Apache 2.0 Licensed][license-image]][license-link] ![MSRV][msrv-image] [![Build Status][build-image]][build-link]

**Like Protocol Buffers, but for signed data.**

Proofbuf is an experimental binary format for structured data. This crate
provides a zero-copy decoder, an encoder, and a `Message` derive macro.
The decoder computes a structured digest as it reads a message. Your
application handles signing and verification.

```toml
[dependencies]
proofbuf = "0.2"
```

The default features include SHA-256 and the derive macro. For `no_std`,
disable default features and enable `sha2` and `proofbuf_derive`.

The wire format and API may change. See the [API documentation][docs-link]
for a working example and the [draft specification] for the design.

## Copyright

Copyright © 2017-2020 Tony Arcieri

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
[license-image]: https://img.shields.io/badge/license-Apache2.0-blue.svg
[license-link]: https://github.com/iqlusioninc/proofbuf/blob/main/LICENSE
[msrv-image]: https://img.shields.io/badge/rustc-1.88+-blue.svg
[build-image]: https://github.com/iqlusioninc/proofbuf/actions/workflows/rust.yml/badge.svg?branch=main
[build-link]: https://github.com/iqlusioninc/proofbuf/actions/workflows/rust.yml

[//]: # (general links)

[draft specification]: https://github.com/iqlusioninc/proofbuf/blob/main/spec/draft-proofbuf-spec.md

# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Proofbuf 0.2.0 (unreleased)

- Rename the library and its derive macro to `proofbuf` and `proofbuf_derive`.
- Use const capacities for `heapless` sequences, e.g. `heapless::Vec<Item, 8>`.

## Earlier releases

These versions predate the Proofbuf crate names. The links below point to
the original changes in the imported Git history.

## 0.2.0 (2020-05-22)
### Added
- Documentation improvements ([#150])

### Changed
- Unify `enum` and `struct` decoding ([#149])

### Removed
- Massive amounts of API surface ([#149])

[#150]: https://github.com/iqlusioninc/proofbuf/commit/520874ed4c64d0901e85991d0d1f06c930beb4f8c4996821b3df8ed2f50942ca
[#149]: https://github.com/iqlusioninc/proofbuf/commit/53edecc4b2258a98ee45aef1f570096e05b67fa1e940b17a46913e37bb17c74e

## 0.1.0 (2020-05-21)
### Added
- Initial Verihash "Merkleized" message hashing support ([#120], [#124], [#125], [#128], [#145])
- Custom derive support for `proofbuf::Message` ([#131], [#135], [#136], [#141])
- `Decode*` traits ([#117])
- `log` feature for tracing message decoding ([#117])
- Builtin types: `Timestamp` and `Uuid` ([#98])

### Changed
- Split error type into `proofbuf::error::{Error, Kind}` ([#127], [#129])
- Ensure encoded/decoded strings are ASCII ([#146])
- Make encoding result immutable ([#105])
- MSRV 1.40+ ([#91])
- Extract `Decodable` trait ([#84])

### Fixed
- Sequence decoding ([#86], [#96])

[#146]: https://github.com/iqlusioninc/proofbuf/commit/17e35655dd1ddb055217eed8e35a36834e876b13bd05637b3f4ab852c1a1a4aa
[#145]: https://github.com/iqlusioninc/proofbuf/commit/38425a9e649ab028ccf7c031346050307890a7cc44b28df20528235e22499dd3
[#141]: https://github.com/iqlusioninc/proofbuf/commit/70642231d30d18b2896b77e884cc0bf4fd8359d00bb289b43397b2b24eeab8a7
[#136]: https://github.com/iqlusioninc/proofbuf/commit/f2b03e47e94c82134b7871aa01bf1d8ea5d4917d103484e313f608118d38accf
[#135]: https://github.com/iqlusioninc/proofbuf/commit/3062038fe2dd98bd1eb5fb12113908f5115cfdc4f7c3e6a09bcf91b9b094c552
[#131]: https://github.com/iqlusioninc/proofbuf/commit/e65adba3955d12cc38c6331cfb6881710bd518b8f7d3934a533d94a8f0a13b5e
[#129]: https://github.com/iqlusioninc/proofbuf/commit/4a12dbf56c8ab479492d669de23d432e777ecc968fd1ca9875da8560082c56bd
[#128]: https://github.com/iqlusioninc/proofbuf/commit/34fa98e8c6e5da258c4a83682f57ec3cc3ebc8595fa72ddcf790e8ceaf39233d
[#127]: https://github.com/iqlusioninc/proofbuf/commit/a1367edd843838d5fb1403101eb04bc29e7df448c9a81a6d7581c5ed7a9e181e
[#125]: https://github.com/iqlusioninc/proofbuf/commit/48d712579c7fcdcf47c0eafba21c7d77b72215c67bc462586dab358362c27335
[#124]: https://github.com/iqlusioninc/proofbuf/commit/6cb7fca51888803ad42daacea02cc8231b295bb386395ff73cb7c9d5071891d0
[#120]: https://github.com/iqlusioninc/proofbuf/commit/b49828fc01e085c9a0ee16c03e7faafc1b0832d9e3a7863a2d567e3ebe16f27f
[#117]: https://github.com/iqlusioninc/proofbuf/commit/af1d8076c01355590ec39dd19b1b4f2e16d0d28618ea4675f0c6b7c0bc3ad644
[#105]: https://github.com/iqlusioninc/proofbuf/commit/1f19a90d573b61fbf3a409ab886a394000240f1b810f239d0df85e68cecd0904
[#98]: https://github.com/iqlusioninc/proofbuf/commit/842cf1072441f53339165c72b3c25d757fe3641a8441e0aa8e4cdea1b600a655
[#96]: https://github.com/iqlusioninc/proofbuf/commit/2db52a4d7236c873b8502331cb5697f9f2094804185d48e4d1aef7dcdf52bab0
[#91]: https://github.com/iqlusioninc/proofbuf/commit/d2f5e992fb79860ce97ac90a045fa47e06e877aa9530bbe5d5a8999c35ed60ac
[#86]: https://github.com/iqlusioninc/proofbuf/commit/f2765c4222ca12e87a7c9fa2fd4408d08fc141ca183010de1568d06d65ebb476
[#84]: https://github.com/iqlusioninc/proofbuf/commit/f94f7149d15c6c0aacd7897602f688b36d9fc426dea70a2f197fc719e45ad36f

## 0.0.1 (2020-02-25)
- Initial release

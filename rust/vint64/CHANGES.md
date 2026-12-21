## [1.0.1] (2020-03-30)

- Use `proptest` crate to check round-trip behavior ([#114])
- Use leading zeroes intrinsic - fixes critical bug ([#112])
- Add `#[inline]` attributes ([#110])

[1.0.1]: https://github.com/iqlusioninc/proofbuf/commit/2c84e102da22347157582ff650489da471a2dae3cf1e940ea54c9465c7439b20
[#114]: https://github.com/iqlusioninc/proofbuf/commit/f18a0866eeab30edc941ebd8d3cc25c99d6b41ff4e1aa7dd3093de81195fccb8
[#112]: https://github.com/iqlusioninc/proofbuf/commit/569efd5c1eb0de26c418ddc2b3a5623b0e09a7e910b7f4422089ee5de256593a
[#110]: https://github.com/iqlusioninc/proofbuf/commit/380e5dd15487ccf7a6d3e8e569a2f5f21079603b015f5ddff382abdd7630ebbf

## [1.0.0] (2020-03-17)

- Add off-by-default `std` feature ([#108])
- Move `zigzag` module under `signed` ([#107])

[1.0.0]: https://github.com/iqlusioninc/proofbuf/commit/38ee71d4eada6fd32aa28f56d40d062ae7d9ba29acceb4be0747a74323774641
[#108]: https://github.com/iqlusioninc/proofbuf/commit/792af77db4ef326feba23b206cf4e3ad92c5b2738af79beb0d7a43fef5d0789d
[#107]: https://github.com/iqlusioninc/proofbuf/commit/b75333685f8a0fdc5f3e84880824c409bb39153021fda22cba4a7c46c759285a

## [0.3.0] (2020-02-28)

- Add `encoded_len()`/`decoded_len()` helpers; loop-free encoder ([#103])
- Use an `enum` for the `Error` type ([#102])
- Move `signed` and `zigzag` encoders into their own modules ([#101])

[0.3.0]: https://github.com/iqlusioninc/proofbuf/commit/e6ce66bea4fdf049e0038b6114f392c14a58a026be415f7eb8de126f94658e10
[#103]: https://github.com/iqlusioninc/proofbuf/commit/9dfafd848fc33de59178d4ed47ce2d74d661925c12f12e8c2cfcf4899309f1c1
[#102]: https://github.com/iqlusioninc/proofbuf/commit/3152583f131eaf9d12abec17f8ca77e1b20ad16bfa3d9c9689abc77e05bb2f89
[#101]: https://github.com/iqlusioninc/proofbuf/commit/6db93c8cabc039e810f58f531ded3993b1ead315c6b52f635bb9e5ce7fbfd6a7

## [0.2.1] (2020-02-25)

- Add `encode_zigzag` and `decode_zigzag` functions ([#76])

[0.2.1]: https://github.com/iqlusioninc/proofbuf/commit/380645d588219343f654d8e49f3b0c95307a2f319c0dadc51b40ad49660fa635
[#76]: https://github.com/iqlusioninc/proofbuf/commit/ed9f684204de9e164fd68e55fb98be41043cb636caf2cf8b00a91b4152702fbb

## [0.2.0] (2020-02-14)

- Add `VInt64::len()` method ([#63])
- Rename `Vint64` -> `VInt64` ([#62])
- Move the crate into the shared repository ([#61])

[0.2.0]: https://github.com/iqlusioninc/proofbuf/commit/d61f26d3eab0c0dbbb45e36b3decfe93159b58412be8f9a62a7a16bc18deb912
[#63]: https://github.com/iqlusioninc/proofbuf/commit/bc01efa90cb2b88b3ccfc0567bc623af390d6f0929e21ec4b2c9bebd74d1636d
[#62]: https://github.com/iqlusioninc/proofbuf/commit/c28ccedeaae80791c5cb7a4acde3147bfccdf3ef54cf9c2208d90dc374cdc694
[#61]: https://github.com/iqlusioninc/proofbuf/commit/1086d544b2adc6c406e70ac634ffbd2c08a22f5b144808b07dc8f7312b6436c8

## 0.1.2 (2020-01-31)

- More documentation improvements

## 0.1.1 (2020-01-30)

- Documentation improvements

## 0.1.0 (2020-01-30)

- Initial release

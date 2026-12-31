# `endonym-macros`

`endonym-macros` is an internal part of [`endonym`](https://crates.io/crates/endonym), a library for language tags such as `pt-BR`. It has the macros `tag!`, `basic_range!` and `extended_range!`, which check a tag or a range when you compile.

Please don't depend on it. The macros only work together with `endonym`, which has them behind a feature.

```bash
cargo add endonym --features macros
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/endonym/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/endonym/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

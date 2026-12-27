# varint-zigzag-codec

`varint-zigzag-codec` encodes integers as LEB128 varints and `ZigZag` for `no_std` targets. It rejects
overlong input and works on slices without allocation and without dependencies.

## Installation

The crate is not published yet; install it from the repository:

```toml
[dependencies]
trysac-varint-zigzag-codec = { git = "https://github.com/Trysac/u617-varint-zigzag-codec" }
```

## Usage

```rust
use varint_zigzag_codec::{decode_u64, encode_u64, zigzag64, DecodeError};

let mut buf = [0u8; 10];
let n = encode_u64(300, &mut buf).unwrap();
assert_eq!(&buf[..n], &[0xAC, 0x02]);
assert_eq!(decode_u64(&[0xAC, 0x02]), Ok((300, 2)));
assert_eq!(decode_u64(&[0x80, 0x00]), Err(DecodeError::Overlong));
assert_eq!(zigzag64(-1), 1);
```

Iterate over consecutive values; the iterator stops after the first error:

```rust
use varint_zigzag_codec::Varints;

let values: Vec<_> = Varints::new(&[0xAC, 0x02, 0x07]).collect();
assert_eq!(values, vec![Ok(300), Ok(7)]);
```

## API

`encode_u32`, `encode_u64`, `encode_i32`, `encode_i64` and the `decode_*` pairs, `decode_u32_lenient`,
`decode_u64_lenient`, `encoded_len_*`, `zigzag32`, `zigzag64`, `unzigzag32`, `unzigzag64`, `Varints`,
`EncodeError` and `DecodeError`. Signed LEB128, 128 bit integers, SIMD decoding and message framing are out of scope.

## How to verify

```text
cargo test --locked
cargo clippy --all-targets --all-features -- -D warnings
cargo run --locked --manifest-path scripts/check/Cargo.toml
```

## Fuzzing

An optional `cargo fuzz` target could feed arbitrary bytes to every decoder. It was not run; the property tests
in the normal gate cover random bytes.

```text
cargo fuzz run decode_all
```

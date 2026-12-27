# Architecture

The crate is a single `no_std` module in `src/lib.rs` with no dependencies and no allocation.

- Encoders write into a caller slice. They compute the needed length first and write nothing when the slice is too short.
- One private decoder handles `u32` and `u64`. It limits the byte count (5 or 10), checks the last byte for overflow and rejects a trailing zero byte as overlong unless the lenient variant is used.
- Signed values go through ZigZag before the unsigned codec.
- `Varints` iterates over a slice and fuses after the first error, so a corrupt stream is never read past the error.
- Errors are `EncodeError` and `DecodeError`, both with a stable `code()`.

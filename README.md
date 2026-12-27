# varint-zigzag-codec

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Trysac/u617-varint-zigzag-codec/actions/workflows/ci.yml/badge.svg)](https://github.com/Trysac/u617-varint-zigzag-codec/actions/workflows/ci.yml)

Encodes integers as LEB128 varints and ZigZag for no_std targets, rejects overlong input and works on slices without allocation

## Problem

Describe in two or three sentences the concrete problem this utility solves, who hits it, and what
they do today without it. Replace this paragraph when the first real feature lands.

## Install

```sh
cargo add trysac-varint-zigzag-codec --git https://github.com/Trysac/u617-varint-zigzag-codec
```

Requires Rust 1.88 or newer. No dependencies outside the standard library.

## Usage

```rust
use varint_zigzag_codec::{Error, normalize};

// normalize trims surrounding whitespace and lower-cases the text.
assert_eq!(normalize("  Hello World ").as_deref(), Ok("hello world"));

// Blank input is rejected explicitly instead of returning an empty string.
assert_eq!(varint_zigzag_codec::normalize("   "), Err(Error::Blank));
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) and [decisions](docs/decisions/)
- [Testing](docs/TESTING.md) and [security](docs/SECURITY.md)
- [Project record](docs/PROJECT.md) and [stack](docs/STACK.md)
- [Changelog](CHANGELOG.md) and [contributing guide](CONTRIBUTING.md)

## How to verify

Run `make ci` from the repository root. It runs the same gate as the factory and CI, and it must pass before a pull request.

## License

[MIT](LICENSE) (c) 2026 Miguel Gomez

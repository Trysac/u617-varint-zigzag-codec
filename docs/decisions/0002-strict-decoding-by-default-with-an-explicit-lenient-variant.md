# Strict decoding by default with an explicit lenient variant

Status: accepted (generated, pending human review)

## Context

Hand-written varint decoders often accept overlong forms, read past the buffer or need the standard library. Accepting several encodings of one value breaks canonical comparison and enables smuggling.

## Decision

The crate is no_std with no allocation and no dependencies. Decoders reject truncated, overflowing and overlong input with typed errors. Lenient decoding for u32 and u64 is a separate function. Signed values use ZigZag over unsigned LEB128.

## Consequences

Each value has exactly one accepted encoding, which makes round trips canonical. Callers who must read legacy data use the lenient functions. Signed LEB128 and 128 bit integers are not supported.

//! Tests of the public API, from outside the crate.

use proptest::prelude::*;

// Its own import group: rustfmt sorts imports within a group.
use varint_zigzag_codec::{
    DecodeError, EncodeError, Varints, decode_i32, decode_i64, decode_u32, decode_u32_lenient,
    decode_u64, decode_u64_lenient, encode_i32, encode_i64, encode_u32, encode_u64,
    encoded_len_i32, encoded_len_i64, encoded_len_u32, encoded_len_u64, unzigzag32, unzigzag64,
    zigzag32, zigzag64,
};

/// Simple, obviously correct shift loop.
fn reference_encode(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let low = (v & 0x7F) as u8;
        v >>= 7;
        if v == 0 {
            out.push(low);
            return out;
        }
        out.push(low | 0x80);
    }
}

#[test]
fn crate_root_is_no_std_without_alloc() {
    let src = include_str!("../src/lib.rs");
    assert!(src.contains("#![no_std]"));
    assert!(!src.contains("extern crate"));
    assert!(!src.contains("use alloc"));
}

#[test]
fn encodes_300() {
    let mut buf = [0u8; 10];
    assert_eq!(encode_u64(300, &mut buf), Ok(2));
    assert_eq!(&buf[..2], &[0xAC, 0x02]);
    assert_eq!(encode_u64(u64::MAX, &mut buf), Ok(10));
    let mut small = [0u8; 9];
    assert_eq!(
        encode_u64(u64::MAX, &mut small),
        Err(EncodeError::BufferTooSmall { needed: 10 })
    );
}

#[test]
#[allow(clippy::unreadable_literal)]
fn literal_max_and_needed_field() {
    assert_eq!(zigzag64(i64::MIN), 18446744073709551615);
    let mut buf = [0u8; 1];
    let err = encode_u64(300, &mut buf).unwrap_err();
    let EncodeError::BufferTooSmall { needed } = err else {
        panic!("wrong error");
    };
    assert_eq!(needed, 2);
}

#[test]
fn decode_leaves_later_bytes_untouched() {
    let data = [0xAC, 0x02, 0xFF, 0xFF];
    assert_eq!(decode_u64(&data), Ok((300, 2)));
    assert_eq!(data, [0xAC, 0x02, 0xFF, 0xFF]);
}

#[test]
fn zigzag_values() {
    assert_eq!(zigzag64(0), 0);
    assert_eq!(zigzag64(-1), 1);
    assert_eq!(zigzag64(1), 2);
    assert_eq!(zigzag64(i64::MIN), 18_446_744_073_709_551_615);
    for v in [0i64, -1, 1, i64::MIN, i64::MAX] {
        assert_eq!(unzigzag64(zigzag64(v)), v);
    }
    assert_eq!(zigzag32(-1), 1);
    assert_eq!(zigzag32(i32::MIN), u32::MAX);
    assert_eq!(unzigzag32(u32::MAX), i32::MIN);
}

#[test]
fn encoded_len_boundaries() {
    assert_eq!(encoded_len_u64(0), 1);
    assert_eq!(encoded_len_u64(127), 1);
    assert_eq!(encoded_len_u64(128), 2);
    assert_eq!(encoded_len_u32(u32::MAX), 5);
    assert_eq!(encoded_len_i64(i64::MIN), 10);
    assert_eq!(encoded_len_i32(-1), 1);
}

#[test]
fn errors_and_lenient() {
    assert_eq!(decode_u64(&[0x80, 0x00]), Err(DecodeError::Overlong));
    assert_eq!(decode_u64_lenient(&[0x80, 0x00]), Ok((0, 2)));
    assert_eq!(decode_u32_lenient(&[0x80, 0x00]), Ok((0, 2)));
    assert_eq!(decode_u32(&[0x80, 0x00]), Err(DecodeError::Overlong));
    assert_eq!(decode_u64(&[]), Err(DecodeError::Truncated));
    assert_eq!(decode_u64(&[0x80]), Err(DecodeError::Truncated));
    assert_eq!(decode_u64(&[0xFF; 10]), Err(DecodeError::Overflow));
    let mut too_big = [0xFFu8; 10];
    too_big[9] = 0x02;
    assert_eq!(decode_u64(&too_big), Err(DecodeError::Overflow));
    too_big[9] = 0x01;
    assert_eq!(decode_u64(&too_big), Ok((u64::MAX, 10)));
    assert_eq!(
        decode_u32(&[0xFF, 0xFF, 0xFF, 0xFF, 0x1F]),
        Err(DecodeError::Overflow)
    );
    assert_eq!(
        decode_u32(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]),
        Ok((u32::MAX, 5))
    );
    assert_eq!(decode_u32(&[0xFF; 5]), Err(DecodeError::Overflow));
    assert_eq!(decode_u32_lenient(&[0xFF; 5]), Err(DecodeError::Overflow));
}

#[test]
fn error_codes_and_messages() {
    assert_eq!(DecodeError::Truncated.code(), "truncated");
    assert_eq!(DecodeError::Overflow.code(), "overflow");
    assert_eq!(DecodeError::Overlong.code(), "overlong");
    let e = EncodeError::BufferTooSmall { needed: 3 };
    assert_eq!(e.code(), "buffer_too_small");
    assert_eq!(e.to_string(), "output buffer too small, 3 bytes needed");
    assert_ne!(DecodeError::Truncated.to_string(), "");
    assert_ne!(DecodeError::Overflow.to_string(), "");
    assert_ne!(DecodeError::Overlong.to_string(), "");
}

#[test]
fn buffer_too_small_writes_nothing() {
    let mut buf = [0xEEu8; 1];
    assert_eq!(
        encode_u64(300, &mut buf),
        Err(EncodeError::BufferTooSmall { needed: 2 })
    );
    assert_eq!(buf, [0xEE]);
    assert_eq!(
        encode_u32(300, &mut []),
        Err(EncodeError::BufferTooSmall { needed: 2 })
    );
    assert_eq!(
        encode_i32(-300, &mut buf),
        Err(EncodeError::BufferTooSmall { needed: 2 })
    );
    assert_eq!(
        encode_i64(-300, &mut buf),
        Err(EncodeError::BufferTooSmall { needed: 2 })
    );
}

#[test]
fn iterator_stops_after_the_first_error() {
    let data = [0x01, 0x02, 0x80, 0x00, 0x05];
    let mut it = Varints::new(&data);
    assert_eq!(it.next(), Some(Ok(1)));
    assert_eq!(it.remaining().len(), 4);
    assert_eq!(it.next(), Some(Ok(2)));
    assert_eq!(it.next(), Some(Err(DecodeError::Overlong)));
    assert_eq!(it.next(), None);
    assert_eq!(it.next(), None);
    let all: Vec<_> = Varints::new(&[0xAC, 0x02, 0x07]).collect();
    assert_eq!(all, vec![Ok(300), Ok(7)]);
    let mut cut = Varints::new(&[0x80]);
    assert_eq!(cut.next(), Some(Err(DecodeError::Truncated)));
    assert_eq!(Varints::new(&[]).next(), None);
}

proptest! {
    #[test]
    fn round_trip_u64(v in any::<u64>()) {
        let mut buf = [0u8; 10];
        let n = encode_u64(v, &mut buf).unwrap();
        prop_assert_eq!(decode_u64(&buf[..n]), Ok((v, n)));
        let expected = reference_encode(v);
        prop_assert_eq!(&buf[..n], expected.as_slice());
    }

    #[test]
    fn encoded_len_matches_the_encoder(v in any::<u64>()) {
        let mut buf = [0u8; 10];
        prop_assert_eq!(encode_u64(v, &mut buf), Ok(encoded_len_u64(v)));
        prop_assert_eq!(encoded_len_u64(v), reference_encode(v).len());
    }

    #[test]
    fn round_trip_u32(v in any::<u32>()) {
        let mut buf = [0u8; 5];
        let n = encode_u32(v, &mut buf).unwrap();
        prop_assert_eq!(decode_u32(&buf[..n]), Ok((v, n)));
    }

    #[test]
    fn round_trip_i64(v in any::<i64>()) {
        let mut buf = [0u8; 10];
        let n = encode_i64(v, &mut buf).unwrap();
        prop_assert_eq!(decode_i64(&buf[..n]), Ok((v, n)));
    }

    #[test]
    fn round_trip_i32(v in any::<i32>()) {
        let mut buf = [0u8; 5];
        let n = encode_i32(v, &mut buf).unwrap();
        prop_assert_eq!(decode_i32(&buf[..n]), Ok((v, n)));
    }

    #[test]
    fn random_bytes_never_panic_and_are_canonical(bytes in proptest::collection::vec(any::<u8>(), 0..16)) {
        let _ = decode_u64_lenient(&bytes);
        let _ = decode_u32_lenient(&bytes);
        let _ = decode_i32(&bytes);
        let _ = decode_i64(&bytes);
        let _ = decode_u32(&bytes);
        let _ = Varints::new(&bytes).count();
        if let Ok((v, n)) = decode_u64(&bytes) {
            prop_assert!(n <= bytes.len());
            let expected = reference_encode(v);
            prop_assert_eq!(&bytes[..n], expected.as_slice());
        }
    }
}

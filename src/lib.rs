// The README is the crate documentation, so its usage examples run as doc tests.
#![no_std]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use core::fmt;

/// Maximum number of bytes of an encoded `u64`.
pub const MAX_LEN_U64: usize = 10;
/// Maximum number of bytes of an encoded `u32`.
pub const MAX_LEN_U32: usize = 5;

/// Why encoding failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodeError {
    /// The output buffer is too short; `needed` bytes are required. No byte was written.
    BufferTooSmall {
        /// Number of bytes the encoding needs.
        needed: usize,
    },
}

impl EncodeError {
    /// Stable machine-readable code of the error.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BufferTooSmall { .. } => "buffer_too_small",
        }
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooSmall { needed } => {
                write!(f, "output buffer too small, {needed} bytes needed")
            }
        }
    }
}

impl core::error::Error for EncodeError {}

/// Why decoding failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecodeError {
    /// The input ended before the last byte of the varint.
    Truncated,
    /// The value does not fit the target type.
    Overflow,
    /// The varint uses more bytes than needed (a trailing zero byte).
    Overlong,
}

impl DecodeError {
    /// Stable machine-readable code of the error.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Truncated => "truncated",
            Self::Overflow => "overflow",
            Self::Overlong => "overlong",
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Truncated => "input ends inside a varint",
            Self::Overflow => "varint does not fit the target type",
            Self::Overlong => "varint is not in its shortest form",
        })
    }
}

impl core::error::Error for DecodeError {}

/// Maps a signed 64-bit integer to an unsigned one so small magnitudes stay small.
#[must_use]
pub const fn zigzag64(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)).cast_unsigned()
}

/// Reverses [`zigzag64`].
#[must_use]
pub const fn unzigzag64(value: u64) -> i64 {
    ((value >> 1) ^ 0u64.wrapping_sub(value & 1)).cast_signed()
}

/// Maps a signed 32-bit integer to an unsigned one so small magnitudes stay small.
#[must_use]
pub const fn zigzag32(value: i32) -> u32 {
    ((value << 1) ^ (value >> 31)).cast_unsigned()
}

/// Reverses [`zigzag32`].
#[must_use]
pub const fn unzigzag32(value: u32) -> i32 {
    ((value >> 1) ^ 0u32.wrapping_sub(value & 1)).cast_signed()
}

/// Number of bytes the varint of a `u64` takes (1 to 10).
#[must_use]
pub fn encoded_len_u64(value: u64) -> usize {
    let bits = 64 - (value | 1).leading_zeros();
    usize::try_from(bits.div_ceil(7)).unwrap_or(MAX_LEN_U64)
}

/// Number of bytes the varint of a `u32` takes (1 to 5).
#[must_use]
pub fn encoded_len_u32(value: u32) -> usize {
    encoded_len_u64(u64::from(value))
}

/// Number of bytes the varint of an `i64` takes after `ZigZag`.
#[must_use]
pub fn encoded_len_i64(value: i64) -> usize {
    encoded_len_u64(zigzag64(value))
}

/// Number of bytes the varint of an `i32` takes after `ZigZag`.
#[must_use]
pub fn encoded_len_i32(value: i32) -> usize {
    encoded_len_u64(u64::from(zigzag32(value)))
}

/// Writes `value` as a LEB128 varint at the start of `buf` and returns the bytes written.
///
/// # Errors
///
/// Returns [`EncodeError::BufferTooSmall`] when `buf` is shorter than the encoding;
/// nothing is written in that case.
pub fn encode_u64(mut value: u64, buf: &mut [u8]) -> Result<usize, EncodeError> {
    let needed = encoded_len_u64(value);
    if buf.len() < needed {
        return Err(EncodeError::BufferTooSmall { needed });
    }
    for (i, slot) in buf.iter_mut().take(needed).enumerate() {
        let low = u8::try_from(value & 0x7F).unwrap_or_default();
        value >>= 7;
        *slot = if i + 1 == needed { low } else { low | 0x80 };
    }
    Ok(needed)
}

/// Writes a `u32` as a varint.
///
/// # Errors
///
/// Returns [`EncodeError::BufferTooSmall`] when `buf` is too short.
pub fn encode_u32(value: u32, buf: &mut [u8]) -> Result<usize, EncodeError> {
    encode_u64(u64::from(value), buf)
}

/// Writes an `i64` as a `ZigZag` varint.
///
/// # Errors
///
/// Returns [`EncodeError::BufferTooSmall`] when `buf` is too short.
pub fn encode_i64(value: i64, buf: &mut [u8]) -> Result<usize, EncodeError> {
    encode_u64(zigzag64(value), buf)
}

/// Writes an `i32` as a `ZigZag` varint.
///
/// # Errors
///
/// Returns [`EncodeError::BufferTooSmall`] when `buf` is too short.
pub fn encode_i32(value: i32, buf: &mut [u8]) -> Result<usize, EncodeError> {
    encode_u64(u64::from(zigzag32(value)), buf)
}

fn decode_raw(
    buf: &[u8],
    max_len: usize,
    last_max: u8,
    lenient: bool,
) -> Result<(u64, usize), DecodeError> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for (i, &byte) in buf.iter().enumerate().take(max_len) {
        let payload = byte & 0x7F;
        if i + 1 == max_len && (byte & 0x80 != 0 || payload > last_max) {
            return Err(DecodeError::Overflow);
        }
        value |= u64::from(payload) << shift;
        if byte & 0x80 == 0 {
            if byte == 0 && i > 0 && !lenient {
                return Err(DecodeError::Overlong);
            }
            return Ok((value, i + 1));
        }
        shift += 7;
    }
    Err(DecodeError::Truncated)
}

/// Decodes a `u64` varint from the start of `buf`; returns the value and the bytes consumed.
/// Later bytes are not touched.
///
/// # Errors
///
/// [`DecodeError::Truncated`], [`DecodeError::Overflow`] or [`DecodeError::Overlong`].
pub fn decode_u64(buf: &[u8]) -> Result<(u64, usize), DecodeError> {
    decode_raw(buf, MAX_LEN_U64, 1, false)
}

/// Like [`decode_u64`] but accepts overlong forms such as `[0x80, 0x00]`.
///
/// # Errors
///
/// [`DecodeError::Truncated`] or [`DecodeError::Overflow`].
pub fn decode_u64_lenient(buf: &[u8]) -> Result<(u64, usize), DecodeError> {
    decode_raw(buf, MAX_LEN_U64, 1, true)
}

/// Decodes a `u32` varint from the start of `buf`.
///
/// # Errors
///
/// [`DecodeError::Truncated`], [`DecodeError::Overflow`] or [`DecodeError::Overlong`].
pub fn decode_u32(buf: &[u8]) -> Result<(u32, usize), DecodeError> {
    let (v, n) = decode_raw(buf, MAX_LEN_U32, 0x0F, false)?;
    Ok((u32::try_from(v).map_err(|_| DecodeError::Overflow)?, n))
}

/// Like [`decode_u32`] but accepts overlong forms.
///
/// # Errors
///
/// [`DecodeError::Truncated`] or [`DecodeError::Overflow`].
pub fn decode_u32_lenient(buf: &[u8]) -> Result<(u32, usize), DecodeError> {
    let (v, n) = decode_raw(buf, MAX_LEN_U32, 0x0F, true)?;
    Ok((u32::try_from(v).map_err(|_| DecodeError::Overflow)?, n))
}

/// Decodes a `ZigZag` `i64` varint.
///
/// # Errors
///
/// Same as [`decode_u64`].
pub fn decode_i64(buf: &[u8]) -> Result<(i64, usize), DecodeError> {
    let (v, n) = decode_u64(buf)?;
    Ok((unzigzag64(v), n))
}

/// Decodes a `ZigZag` `i32` varint.
///
/// # Errors
///
/// Same as [`decode_u32`].
pub fn decode_i32(buf: &[u8]) -> Result<(i32, usize), DecodeError> {
    let (v, n) = decode_u32(buf)?;
    Ok((unzigzag32(v), n))
}

/// Iterator over consecutive `u64` varints in a slice. It stops after the first error.
#[derive(Debug, Clone)]
pub struct Varints<'a> {
    rest: &'a [u8],
    failed: bool,
}

impl<'a> Varints<'a> {
    /// Creates an iterator over the varints in `buf`.
    #[must_use]
    pub const fn new(buf: &'a [u8]) -> Self {
        Self {
            rest: buf,
            failed: false,
        }
    }

    /// Bytes not yet consumed.
    #[must_use]
    pub const fn remaining(&self) -> &'a [u8] {
        self.rest
    }
}

impl Iterator for Varints<'_> {
    type Item = Result<u64, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.rest.is_empty() {
            return None;
        }
        match decode_u64(self.rest) {
            Ok((value, used)) => {
                self.rest = &self.rest[used..];
                Some(Ok(value))
            }
            Err(err) => {
                self.failed = true;
                Some(Err(err))
            }
        }
    }
}

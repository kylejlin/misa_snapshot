use super::*;

pub struct Uleb128Iter {
    current: u64,
    done: bool,
}

impl Iterator for Uleb128Iter {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let payload = (self.current & 0x7F) as u8;
        self.current >>= 7;

        if self.current == 0 {
            self.done = true;
            return Some(payload);
        }

        Some(0x80 | payload)
    }
}

impl iter::FusedIterator for Uleb128Iter {}

pub trait IntoUleb128Iter {
    fn into_uleb128_bytes(self) -> Uleb128Iter;
}

impl IntoUleb128Iter for u64 {
    fn into_uleb128_bytes(self) -> Uleb128Iter {
        Uleb128Iter {
            current: self,
            done: false,
        }
    }
}

/// If `src` begins with a terminated ULEB128 byte sequence of length `l` that represents a some u64 `v`,
/// this function returns `Ok((v, l))`.
///
/// Otherwise:
/// 1. If `src` yields `None` before yielding a terminal byte,
///    then the function returns `Err(None)`.
/// 2. If `src` yields a terminated ULEB128 byte sequence that represents either a non-canonical `0` or some number greater than `u64::MAX`,
///    then the function returns `Err(Some(i))` where `i` is the index of the terminal byte.
/// 3. If `src` yields continuation bytes forever, then this function never returns.
pub fn read_uleb128<I>(src: I) -> Result<(u64, usize), Option<usize>>
where
    I: IntoIterator<Item = u8>,
{
    let mut src = src.into_iter().peekable();

    if src.peek().copied() == Some(0u8) {
        return Ok((0, 1));
    }

    read_non_zero_uleb128(src).map(|(v, l)| (v.get(), l))
}

/// If `src` begins with a terminated ULEB128 byte sequence of length `l` that represents a some NonZeroU64 `v`,
/// this function returns `Ok((v, l))`.
///
/// Otherwise:
/// 1. If `src` yields `None` before yielding a terminal byte,
///    then the function returns `Err(None)`.
/// 2. If `src` yields a terminated ULEB128 byte sequence that represents either `0` or some number greater than `u64::MAX`,
///    then the function returns `Err(Some(i))` where `i` is the index of the terminal byte.
/// 3. If `src` yields continuation bytes forever, then this function never returns.
fn read_non_zero_uleb128<I>(src: I) -> Result<(NonZeroU64, usize), Option<usize>>
where
    I: IntoIterator<Item = u8>,
{
    const NUM_OF_BYTES_THAT_CAN_SKIP_BOUNDS_CHECK: usize = (u64::BITS / 7) as usize;
    const REMAINING_BIT_COUNT: usize = (u64::BITS % 7) as usize;
    const REMAINING_PAYLOAD_MAX: u64 = (1u64 << REMAINING_BIT_COUNT) - 1;
    const fn is_terminal(b: u8) -> bool {
        b < 0x80
    }

    let mut src = src.into_iter();

    let mut out = 0u64;
    let mut shift_amount = 0;

    for byte_index in 0..NUM_OF_BYTES_THAT_CAN_SKIP_BOUNDS_CHECK {
        let Some(byte) = src.next() else {
            return Err(None);
        };

        let payload = (byte & 0x7F) as u64;

        out |= payload << shift_amount;
        shift_amount += 7;

        if is_terminal(byte) {
            let Some(out) = NonZeroU64::new(out) else {
                // INVALID BYTE: Terminates byte sequence with `out` value of `0`.
                return Err(Some(byte_index));
            };
            return Ok((out, byte_index + 1));
        }
    }

    // Check the last possible byte of a valid sequence.
    {
        let byte_index = NUM_OF_BYTES_THAT_CAN_SKIP_BOUNDS_CHECK;
        let Some(byte) = src.next() else {
            return Err(None);
        };

        let payload = (byte & 0x7F) as u64;

        if payload > REMAINING_PAYLOAD_MAX {
            // INVALID BYTE: Causes `out` to overflow.
            return Err(Some(byte_index));
        }

        out |= payload << shift_amount;

        if is_terminal(byte) {
            let Some(out) = NonZeroU64::new(out) else {
                // INVALID BYTE: Terminates byte sequence with `out` value of `0`.
                return Err(Some(byte_index));
            };
            return Ok((out, byte_index + 1));
        }
    }

    // If we reach this point, we know for certain that the sequence is invalid.
    // When this happens, we keep consuming items from `src` until either one of the following is yielded...
    // 1. `None` => Return `Err(None)`, since we reached the End of Input before seeing a terminal byte.
    // 2. `Some(b)` where `is_terminal(b)` => We know the terminal is invalid since it would either
    //     cause `out == 0` or `out` to overflow `u64::MAX`.
    //     Therefore, we return `Err(Some(i))` where `i` is the index of `b`.
    // 3. `src` yields infinite continuation (i.e., non-terminal) bytes => This function diverges.
    Err(src
        .position(is_terminal)
        .map(|i| 1 + NUM_OF_BYTES_THAT_CAN_SKIP_BOUNDS_CHECK + i))
}

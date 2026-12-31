//! The module's side of extension API 1 (ADR 0007, Amendment 2): the host
//! asks `alloc` for room, writes the text and the context there and calls
//! `run`. This is the only code of the module with `unsafe`: the host
//! gives addresses, and reading them needs it. Every call is a new
//! instance, so what is allocated is never freed.

#![allow(unsafe_code)]

use crate::{LineEnding, Options, format};

/// The one command, `command.1` of the package.
const FORMAT_SQL: i32 = 1;

/// The answer to one call: 0 and the new text, or 1 and a message.
pub fn respond(command: i32, input: &[u8], context: &[u8]) -> Vec<u8> {
    let result = if command != FORMAT_SQL {
        Err("Unknown command.".to_string())
    } else {
        std::str::from_utf8(input)
            .map_err(|_| "The text is not UTF-8.".to_string())
            .and_then(|text| format(text, options(context)))
    };
    let (kind, text) = match result {
        Ok(text) => (0, text),
        Err(message) => (1, message),
    };
    let mut answer = Vec::with_capacity(text.len() + 1);
    answer.push(kind);
    answer.extend_from_slice(text.as_bytes());
    answer
}

/// The `key=value` lines of the context; defaults for what is missing.
fn options(context: &[u8]) -> Options {
    let mut options = Options {
        tab_width: 4,
        line_ending: LineEnding::Lf,
    };
    for line in String::from_utf8_lossy(context).lines() {
        match line.split_once('=') {
            Some(("tab_width", value)) => {
                options.tab_width = value.parse().unwrap_or(options.tab_width);
            }
            Some(("line_ending", "crlf")) => options.line_ending = LineEnding::CrLf,
            Some(("line_ending", "cr")) => options.line_ending = LineEnding::Cr,
            _ => {}
        }
    }
    options
}

/// Room for `len` bytes, apart from every other allocation.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn alloc(len: i32) -> *mut u8 {
    // A negative length is more than there is: the module stops.
    let mut room = std::mem::ManuallyDrop::new(vec![0_u8; len as u32 as usize]);
    room.as_mut_ptr()
}

/// # Safety
/// `at` and `len` are what [`alloc`] gave and was asked for, and the bytes
/// are not written to while the slice is used.
unsafe fn given<'a>(at: *const u8, len: i32) -> &'a [u8] {
    // SAFETY: the caller's promise; `alloc` initialised the bytes, and they
    // are never freed.
    unsafe { std::slice::from_raw_parts(at, len as u32 as usize) }
}

/// API 1's `run`: the answer's address in the high 32 bits, its length in
/// the low 32.
///
/// # Safety
/// The addresses and lengths are those of two [`alloc`] calls.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn run(
    command: i32,
    input: *const u8,
    input_len: i32,
    context: *const u8,
    context_len: i32,
) -> i64 {
    // SAFETY: passed on from this function's caller, the host.
    let (input, context) = unsafe { (given(input, input_len), given(context, context_len)) };
    let answer = respond(command, input, context).leak();
    // Addresses of `wasm32` have 32 bits.
    pack(answer.as_ptr() as usize as u32, answer.len() as u32)
}

fn pack(at: u32, len: u32) -> i64 {
    (u64::from(at) << 32 | u64::from(len)) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_is_high_and_the_length_low() {
        assert_eq!(pack(0x0001_0000, 5) as u64, 0x0001_0000_0000_0005);
        assert_eq!(pack(0x8000_0000, 0) as u64, 0x8000_0000_0000_0000);
    }

    #[test]
    fn what_is_written_into_the_room_is_what_is_read() {
        let room = alloc(3);
        // SAFETY: `alloc` gave three bytes that are ours.
        unsafe {
            std::ptr::copy_nonoverlapping(b"abc".as_ptr(), room, 3);
            assert_eq!(given(room, 3), b"abc");
        }
    }
}

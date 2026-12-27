//! Minimal zero-dependency ABI SDK for official MirageLink `.mlplug` Wasm plugins.
//!
//! Wire formats match `core/mirage-pipeline/src/abi.rs` 1:1.

extern crate alloc;

use alloc::alloc::{alloc, dealloc, Layout};
use alloc::vec::Vec;

pub const AUDIO_HEADER_LEN: usize = 12;
pub const GPS_WIRE_LEN: usize = 41;
pub const SENSOR_WIRE_LEN: usize = 25;

#[no_mangle]
pub extern "C" fn ml_alloc(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let Ok(layout) = Layout::from_size_align(len as usize, 8) else {
        return 0;
    };
    let ptr = unsafe { alloc(layout) };
    ptr as i32
}

#[no_mangle]
pub extern "C" fn ml_dealloc(ptr: i32, len: i32) {
    if ptr == 0 || len <= 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len as usize, 8) {
        unsafe { dealloc(ptr as *mut u8, layout) };
    }
}

pub fn pack_ptr_len(ptr: u32, len: u32) -> i64 {
    (((ptr as u64) << 32) | (len as u64)) as i64
}

pub fn return_bytes(bytes: &[u8]) -> i64 {
    if bytes.is_empty() {
        return 0;
    }
    let ptr = ml_alloc(bytes.len() as i32);
    if ptr == 0 {
        return 0;
    }
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
    }
    pack_ptr_len(ptr as u32, bytes.len() as u32)
}

pub unsafe fn slice_from_raw<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    core::slice::from_raw_parts(ptr as *const u8, len as usize)
}

pub fn decode_event(payload: &[u8]) -> Option<(&str, u64, &[u8])> {
    if payload.is_empty() {
        return None;
    }
    let ch_len = payload[0] as usize;
    let header_end = 1 + ch_len + 8 + 4;
    if ch_len == 0 || payload.len() < header_end {
        return None;
    }
    let channel = core::str::from_utf8(&payload[1..1 + ch_len]).ok()?;
    let pts_us = u64::from_le_bytes(payload[1 + ch_len..1 + ch_len + 8].try_into().ok()?);
    let len_off = 1 + ch_len + 8;
    let body_len = u32::from_le_bytes(payload[len_off..len_off + 4].try_into().ok()?) as usize;
    let body = &payload[header_end..];
    if body.len() != body_len {
        return None;
    }
    Some((channel, pts_us, body))
}

pub fn encode_event(channel: &str, pts_us: u64, body: &[u8]) -> Vec<u8> {
    let ch_bytes = channel.as_bytes();
    let mut out = Vec::with_capacity(1 + ch_bytes.len() + 8 + 4 + body.len());
    out.push(ch_bytes.len() as u8);
    out.extend_from_slice(ch_bytes);
    out.extend_from_slice(&pts_us.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out
}

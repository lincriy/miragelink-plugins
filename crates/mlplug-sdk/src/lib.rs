//! Zero-dependency Rust ABI SDK for official MirageLink `.mlplug` Wasm plugins.
//!
//! Wire formats match `core/mirage-pipeline/src/abi.rs` and host imports match
//! `mirage:host/v1` in `core/mirage-pipeline/src/wasmtime_backend.rs` 1:1.

extern crate alloc;

use alloc::alloc::{alloc, dealloc, Layout};
use alloc::vec::Vec;

pub const AUDIO_HEADER_LEN: usize = 12;
pub const GPS_WIRE_LEN: usize = 41;
pub const SENSOR_WIRE_LEN: usize = 25;

// ==================== Guest Memory ABI ====================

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

/// # Safety
/// Caller must pass a valid `(ptr, len)` range allocated in guest linear memory.
pub unsafe fn slice_from_raw<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    core::slice::from_raw_parts(ptr as *const u8, len as usize)
}

// ==================== Host Imports (`mirage:host/v1`) ====================

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "mirage:host/v1")]
extern "C" {
    fn ml_log(ptr: i32, len: i32);
    fn ml_overlay_commit(ptr: i32, len: i32) -> i32;
    fn ml_shader_set_uniform(name_ptr: i32, name_len: i32, value: f32) -> i32;
    fn ml_shader_set_uniform_v(
        name_ptr: i32,
        name_len: i32,
        values_ptr: i32,
        count: i32,
    ) -> i32;
}

/// Emits a structured log line to MirageLink's plugin runtime log console.
pub fn host_log(message: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        ml_log(message.as_ptr() as i32, message.len() as i32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
    }
}

/// Commits a `mirage:overlay/v1` JSON document to the video compositor (requires `allow_overlay`).
pub fn host_overlay_commit(json_bytes: &[u8]) -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        ml_overlay_commit(json_bytes.as_ptr() as i32, json_bytes.len() as i32) != 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        !json_bytes.is_empty()
    }
}

/// Updates a scalar GLSL shader uniform declared in `manifest.json` (requires `allow_shader_uniforms`).
pub fn host_shader_set_uniform(name: &str, value: f32) -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        ml_shader_set_uniform(name.as_ptr() as i32, name.len() as i32, value) != 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        !name.is_empty() && value.is_finite()
    }
}

/// Updates a vector GLSL shader uniform (1..=4 floats) declared in `manifest.json`.
pub fn host_shader_set_uniform_v(name: &str, values: &[f32]) -> bool {
    if values.is_empty() || values.len() > 4 {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    unsafe {
        ml_shader_set_uniform_v(
            name.as_ptr() as i32,
            name.len() as i32,
            values.as_ptr() as i32,
            values.len() as i32,
        ) != 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        !name.is_empty() && values.iter().all(|v| v.is_finite())
    }
}

// ==================== Event Envelope & Typed Wire Codecs ====================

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpsFrame {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f32,
    pub speed: f32,
    pub bearing: f32,
    pub accuracy: f32,
    pub ts_ms: u64,
    pub location_source: u8,
}

impl GpsFrame {
    pub fn decode(body: &[u8]) -> Option<Self> {
        if body.len() != GPS_WIRE_LEN {
            return None;
        }
        let latitude = f64::from_le_bytes(body[0..8].try_into().ok()?);
        let longitude = f64::from_le_bytes(body[8..16].try_into().ok()?);
        if !latitude.is_finite() || !longitude.is_finite() {
            return None;
        }
        Some(Self {
            latitude,
            longitude,
            altitude: f32::from_le_bytes(body[16..20].try_into().ok()?),
            speed: f32::from_le_bytes(body[20..24].try_into().ok()?),
            bearing: f32::from_le_bytes(body[24..28].try_into().ok()?),
            accuracy: f32::from_le_bytes(body[28..32].try_into().ok()?),
            ts_ms: u64::from_le_bytes(body[32..40].try_into().ok()?),
            location_source: body[40],
        })
    }

    pub fn encode(&self) -> [u8; GPS_WIRE_LEN] {
        let mut out = [0u8; GPS_WIRE_LEN];
        out[0..8].copy_from_slice(&self.latitude.to_le_bytes());
        out[8..16].copy_from_slice(&self.longitude.to_le_bytes());
        out[16..20].copy_from_slice(&self.altitude.to_le_bytes());
        out[20..24].copy_from_slice(&self.speed.to_le_bytes());
        out[24..28].copy_from_slice(&self.bearing.to_le_bytes());
        out[28..32].copy_from_slice(&self.accuracy.to_le_bytes());
        out[32..40].copy_from_slice(&self.ts_ms.to_le_bytes());
        out[40] = self.location_source;
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SensorSample {
    pub sensor_type: u8,
    pub seq: u32,
    pub client_ts_ns: u64,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl SensorSample {
    pub fn decode(body: &[u8]) -> Option<Self> {
        if body.len() != SENSOR_WIRE_LEN {
            return None;
        }
        let x = f32::from_le_bytes(body[13..17].try_into().ok()?);
        let y = f32::from_le_bytes(body[17..21].try_into().ok()?);
        let z = f32::from_le_bytes(body[21..25].try_into().ok()?);
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }
        Some(Self {
            sensor_type: body[0],
            seq: u32::from_le_bytes(body[1..5].try_into().ok()?),
            client_ts_ns: u64::from_le_bytes(body[5..13].try_into().ok()?),
            x,
            y,
            z,
        })
    }

    pub fn encode(&self) -> [u8; SENSOR_WIRE_LEN] {
        let mut out = [0u8; SENSOR_WIRE_LEN];
        out[0] = self.sensor_type;
        out[1..5].copy_from_slice(&self.seq.to_le_bytes());
        out[5..13].copy_from_slice(&self.client_ts_ns.to_le_bytes());
        out[13..17].copy_from_slice(&self.x.to_le_bytes());
        out[17..21].copy_from_slice(&self.y.to_le_bytes());
        out[21..25].copy_from_slice(&self.z.to_le_bytes());
        out
    }
}

// ==================== Reusable DSP & Filter Primitives ====================

/// Direct-Form II Transposed biquad filter (48 kHz audio EQ / HPF).
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
    pub z1: f32,
    pub z2: f32,
}

impl Biquad {
    pub const fn new(b0: f32, b1: f32, b2: f32, a1: f32, a2: f32) -> Self {
        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// One-Euro Filter axis: rock-solid low-speed smoothing with ultra-low lag on fast motion.
#[derive(Debug, Clone, Copy)]
pub struct OneEuroAxis {
    pub initialized: bool,
    pub prev_x: f32,
    pub prev_dx: f32,
}

impl OneEuroAxis {
    pub const fn new() -> Self {
        Self {
            initialized: false,
            prev_x: 0.0,
            prev_dx: 0.0,
        }
    }

    pub fn filter(&mut self, x: f32, dt_sec: f32, min_cutoff: f32, beta: f32, d_cutoff: f32) -> f32 {
        if !self.initialized {
            self.initialized = true;
            self.prev_x = x;
            self.prev_dx = 0.0;
            return x;
        }
        let dt = dt_sec.clamp(0.002, 0.25);
        let dx = (x - self.prev_x) / dt;
        let a_d = smoothing_alpha(dt, d_cutoff);
        let ed_x = self.prev_dx + a_d * (dx - self.prev_dx);
        let cutoff = min_cutoff + beta * ed_x.abs();
        let a = smoothing_alpha(dt, cutoff);
        let filtered = self.prev_x + a * (x - self.prev_x);
        self.prev_x = filtered;
        self.prev_dx = ed_x;
        filtered
    }
}

#[inline]
fn smoothing_alpha(dt: f32, cutoff_hz: f32) -> f32 {
    let tau = 1.0 / (2.0 * core::f32::consts::PI * cutoff_hz.max(0.05));
    1.0 / (1.0 + tau / dt)
}

/// Fast smooth soft-clipper (`tanh`-like cubic saturation) to prevent harsh digital clipping.
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    let c = x.clamp(-1.5, 1.5);
    (c - (c * c * c) / 6.75).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_gps_sensor_roundtrip() {
        let gps = GpsFrame {
            latitude: 31.2304,
            longitude: 121.4737,
            altitude: 18.5,
            speed: 1.4,
            bearing: 215.0,
            accuracy: 3.2,
            ts_ms: 1_700_000_000_000,
            location_source: 2,
        };
        let env = encode_event("gps", 12345, &gps.encode());
        let (ch, pts, body) = decode_event(&env).unwrap();
        assert_eq!(ch, "gps");
        assert_eq!(pts, 12345);
        assert_eq!(GpsFrame::decode(body).unwrap(), gps);

        let sensor = SensorSample {
            sensor_type: 1,
            seq: 9,
            client_ts_ns: 99_000_000,
            x: 0.12,
            y: -0.34,
            z: 9.81,
        };
        let s_env = encode_event("sensor", 99_000, &sensor.encode());
        let (sch, _, sbody) = decode_event(&s_env).unwrap();
        assert_eq!(sch, "sensor");
        assert_eq!(SensorSample::decode(sbody).unwrap(), sensor);
    }

    #[test]
    fn one_euro_suppresses_stationary_jitter_while_tracking_fast_motion() {
        let mut axis = OneEuroAxis::new();
        let mut stationary_var = 0.0_f32;
        for i in 0..40 {
            let noisy = if i % 2 == 0 { 0.4 } else { -0.4 };
            let out = axis.filter(noisy, 0.02, 1.0, 0.08, 1.0);
            if i > 10 {
                stationary_var += out * out;
            }
        }
        assert!(stationary_var < 0.8, "jitter should be strongly damped: {stationary_var}");

        // Fast jump should track quickly without lagging behind by seconds
        let mut last = 0.0;
        for _ in 0..8 {
            last = axis.filter(10.0, 0.02, 1.0, 0.25, 1.0);
        }
        assert!(last > 7.5, "fast motion should track responsively: {last}");
    }
}

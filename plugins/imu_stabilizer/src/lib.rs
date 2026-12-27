pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{decode_event, encode_event, return_bytes, slice_from_raw, SENSOR_WIRE_LEN};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const MAX_SLOTS: usize = 8;
static SLOT_INIT: [AtomicBool; MAX_SLOTS] = [const { AtomicBool::new(false) }; MAX_SLOTS];
static SLOT_X: [AtomicU32; MAX_SLOTS] = [const { AtomicU32::new(0) }; MAX_SLOTS];
static SLOT_Y: [AtomicU32; MAX_SLOTS] = [const { AtomicU32::new(0) }; MAX_SLOTS];
static SLOT_Z: [AtomicU32; MAX_SLOTS] = [const { AtomicU32::new(0) }; MAX_SLOTS];

#[no_mangle]
pub extern "C" fn ml_on_event(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    let Some((channel, pts_us, body)) = decode_event(input) else {
        return 0;
    };
    if channel != "sensor" || body.len() != SENSOR_WIRE_LEN {
        return 0;
    }
    let sensor_type = body[0] as usize;
    let slot = sensor_type % MAX_SLOTS;
    let x = f32::from_le_bytes(body[13..17].try_into().unwrap());
    let y = f32::from_le_bytes(body[17..21].try_into().unwrap());
    let z = f32::from_le_bytes(body[21..25].try_into().unwrap());
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return 0;
    }

    // Per-sensor-type EMA low-pass filter (accel, gyro, magnetometer, barometer, light, proximity).
    let alpha = match sensor_type {
        1 => 0.25_f32, // Accelerometer
        2 => 0.22_f32, // Gyroscope
        3 => 0.18_f32, // Magnetometer
        _ => 0.20_f32, // Barometer / Light / Proximity
    };
    let (nx, ny, nz) = if !SLOT_INIT[slot].swap(true, Ordering::Relaxed) {
        (x, y, z)
    } else {
        let px = f32::from_bits(SLOT_X[slot].load(Ordering::Relaxed));
        let py = f32::from_bits(SLOT_Y[slot].load(Ordering::Relaxed));
        let pz = f32::from_bits(SLOT_Z[slot].load(Ordering::Relaxed));
        (
            px + alpha * (x - px),
            py + alpha * (y - py),
            pz + alpha * (z - pz),
        )
    };
    SLOT_X[slot].store(nx.to_bits(), Ordering::Relaxed);
    SLOT_Y[slot].store(ny.to_bits(), Ordering::Relaxed);
    SLOT_Z[slot].store(nz.to_bits(), Ordering::Relaxed);

    let mut out_body = body.to_vec();
    out_body[13..17].copy_from_slice(&nx.to_le_bytes());
    out_body[17..21].copy_from_slice(&ny.to_le_bytes());
    out_body[21..25].copy_from_slice(&nz.to_le_bytes());
    let encoded = encode_event(channel, pts_us, &out_body);
    return_bytes(&encoded)
}

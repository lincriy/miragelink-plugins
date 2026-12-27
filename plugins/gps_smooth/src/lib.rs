pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{decode_event, encode_event, return_bytes, slice_from_raw, GPS_WIRE_LEN};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static INIT: AtomicBool = AtomicBool::new(false);
static LAT_BITS: AtomicU64 = AtomicU64::new(0);
static LON_BITS: AtomicU64 = AtomicU64::new(0);

#[no_mangle]
pub extern "C" fn ml_on_event(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    let Some((channel, pts_us, body)) = decode_event(input) else {
        return 0;
    };
    if channel != "gps" || body.len() != GPS_WIRE_LEN {
        return 0;
    }
    let lat = f64::from_le_bytes(body[0..8].try_into().unwrap());
    let lon = f64::from_le_bytes(body[8..16].try_into().unwrap());
    if !lat.is_finite() || !lon.is_finite() {
        return 0;
    }

    let (next_lat, next_lon) = if !INIT.swap(true, Ordering::Relaxed) {
        (lat, lon)
    } else {
        let prev_lat = f64::from_bits(LAT_BITS.load(Ordering::Relaxed));
        let prev_lon = f64::from_bits(LON_BITS.load(Ordering::Relaxed));
        // Jump clamp (~500m) + smooth EMA filter (alpha = 0.28).
        let dlat = (lat - prev_lat).clamp(-0.0045, 0.0045);
        let dlon = (lon - prev_lon).clamp(-0.0045, 0.0045);
        (prev_lat + dlat * 0.28, prev_lon + dlon * 0.28)
    };
    LAT_BITS.store(next_lat.to_bits(), Ordering::Relaxed);
    LON_BITS.store(next_lon.to_bits(), Ordering::Relaxed);

    let mut out_body = body.to_vec();
    out_body[0..8].copy_from_slice(&next_lat.to_le_bytes());
    out_body[8..16].copy_from_slice(&next_lon.to_le_bytes());
    let encoded = encode_event(channel, pts_us, &out_body);
    return_bytes(&encoded)
}

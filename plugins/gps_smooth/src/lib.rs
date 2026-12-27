//! Official MirageLink Sensor Plugin: `gps_smooth`
//!
//! Adaptive GPS trajectory stabilizer:
//! - Rejects impossible teleport spikes (> 85 m/s jump clamped smoothly).
//! - Adaptive smoothing gain: rock-solid when stationary/walking, responsive at highway speeds.
//! - Circular shortest-arc bearing smoothing (handles 359° <-> 1° wraparound cleanly).

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{decode_event, encode_event, return_bytes, slice_from_raw, GpsFrame, GPS_WIRE_LEN};
use std::sync::Mutex;

struct GpsFilterState {
    initialized: bool,
    lat: f64,
    lon: f64,
    alt: f32,
    bearing: f32,
    last_ts_ms: u64,
}

impl GpsFilterState {
    const fn new() -> Self {
        Self {
            initialized: false,
            lat: 0.0,
            lon: 0.0,
            alt: 0.0,
            bearing: 0.0,
            last_ts_ms: 0,
        }
    }

    fn filter(&mut self, mut gps: GpsFrame) -> GpsFrame {
        if !self.initialized {
            self.initialized = true;
            self.lat = gps.latitude;
            self.lon = gps.longitude;
            self.alt = gps.altitude;
            self.bearing = gps.bearing;
            self.last_ts_ms = gps.ts_ms;
            return gps;
        }

        let dt_sec = if gps.ts_ms > self.last_ts_ms {
            ((gps.ts_ms - self.last_ts_ms) as f64 / 1000.0).clamp(0.05, 5.0)
        } else {
            0.25
        };
        self.last_ts_ms = gps.ts_ms;

        // Clamp unrealistic single-tick teleport spikes (~0.00075 deg/s ≈ 83 m/s)
        let max_step = 0.00075 * dt_sec;
        let dlat = (gps.latitude - self.lat).clamp(-max_step, max_step);
        let dlon = (gps.longitude - self.lon).clamp(-max_step, max_step);

        // Adaptive alpha: higher smoothing when accuracy is poor or speed is low
        let speed_factor = (gps.speed.max(0.0) as f64 / 15.0).clamp(0.0, 1.0);
        let acc_penalty = (gps.accuracy.max(1.0) as f64 / 25.0).clamp(0.2, 1.0);
        let alpha = (0.18 + 0.42 * speed_factor) * (1.15 - 0.55 * acc_penalty);
        let alpha = alpha.clamp(0.10, 0.68);

        self.lat += dlat * alpha;
        self.lon += dlon * alpha;
        self.alt += (gps.altitude - self.alt) * 0.22;

        // Shortest-arc circular bearing interpolation
        let mut db = (gps.bearing - self.bearing) % 360.0;
        if db > 180.0 {
            db -= 360.0;
        } else if db < -180.0 {
            db += 360.0;
        }
        self.bearing = (self.bearing + db * 0.30).rem_euclid(360.0);

        gps.latitude = self.lat;
        gps.longitude = self.lon;
        gps.altitude = self.alt;
        gps.bearing = self.bearing;
        gps
    }
}

static STATE: Mutex<GpsFilterState> = Mutex::new(GpsFilterState::new());

#[no_mangle]
pub extern "C" fn ml_on_event(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    let Some((channel, pts_us, body)) = decode_event(input) else {
        return 0;
    };
    if channel != "gps" || body.len() != GPS_WIRE_LEN {
        return 0;
    }
    let Some(gps) = GpsFrame::decode(body) else {
        return 0;
    };
    let filtered = STATE.lock().unwrap_or_else(|e| e.into_inner()).filter(gps);
    let encoded = encode_event(channel, pts_us, &filtered.encode());
    return_bytes(&encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_teleport_spike_and_wraps_bearing() {
        let mut st = GpsFilterState::new();
        let base = GpsFrame {
            latitude: 31.2304,
            longitude: 121.4737,
            altitude: 15.0,
            speed: 1.0,
            bearing: 358.0,
            accuracy: 6.0,
            ts_ms: 1000,
            location_source: 2,
        };
        st.filter(base);

        // Teleport 2 degrees away in 200ms should be heavily clamped
        let spike = GpsFrame {
            latitude: 33.2304,
            longitude: 123.4737,
            bearing: 2.0,
            ts_ms: 1200,
            ..base
        };
        let out = st.filter(spike);
        assert!((out.latitude - 31.2304).abs() < 0.001, "spike clamped: {}", out.latitude);
        assert!(out.bearing > 358.0 || out.bearing < 3.0, "bearing wrapped smoothly: {}", out.bearing);
    }
}

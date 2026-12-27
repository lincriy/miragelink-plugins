//! Official MirageLink Multi-Sensor Plugin: `imu_stabilizer`
//!
//! Per-sensor-type One-Euro Filter covering ALL Android sensor streams:
//! - Type 1: Accelerometer (m/s²)
//! - Type 2: Magnetometer (µT)
//! - Type 4: Gyroscope (rad/s)
//! - Type 5: Ambient Light (lx)
//! - Type 6: Barometer / Pressure (hPa)
//! - Type 8: Proximity (cm)
//! - Type 9/10/11: Gravity, Linear Accel, Rotation Vector
//!
//! Low-speed jitter is heavily damped while sudden intentional motion passes with minimal lag.

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{
    decode_event, encode_event, return_bytes, slice_from_raw, OneEuroAxis, SensorSample,
    SENSOR_WIRE_LEN,
};
use std::sync::Mutex;

const MAX_SENSOR_TYPES: usize = 32;

#[derive(Clone, Copy)]
struct SensorChannelFilter {
    x: OneEuroAxis,
    y: OneEuroAxis,
    z: OneEuroAxis,
    last_ts_ns: u64,
}

impl SensorChannelFilter {
    const fn new() -> Self {
        Self {
            x: OneEuroAxis::new(),
            y: OneEuroAxis::new(),
            z: OneEuroAxis::new(),
            last_ts_ns: 0,
        }
    }

    fn params_for(sensor_type: u8) -> (f32, f32, f32) {
        // (min_cutoff_hz, beta_responsiveness, d_cutoff_hz)
        match sensor_type {
            1 => (1.4, 0.12, 1.0),  // Accelerometer
            2 => (0.9, 0.05, 1.0),  // Magnetometer (extra steady against EMI)
            4 => (2.0, 0.18, 1.2),  // Gyroscope (crisp turn response)
            5 => (0.6, 0.04, 0.8),  // Ambient light (anti-flicker)
            6 => (0.4, 0.02, 0.6),  // Barometer / altitude
            8 => (3.0, 0.25, 1.5),  // Proximity (fast pocket/ear switch)
            _ => (1.2, 0.10, 1.0),  // Gravity / rotation / others
        }
    }

    fn filter(&mut self, mut sample: SensorSample) -> SensorSample {
        let dt_sec = if self.last_ts_ns > 0 && sample.client_ts_ns > self.last_ts_ns {
            ((sample.client_ts_ns - self.last_ts_ns) as f32 / 1_000_000_000.0).clamp(0.002, 0.25)
        } else {
            0.02
        };
        self.last_ts_ns = sample.client_ts_ns;
        let (min_cut, beta, d_cut) = Self::params_for(sample.sensor_type);
        sample.x = self.x.filter(sample.x, dt_sec, min_cut, beta, d_cut);
        sample.y = self.y.filter(sample.y, dt_sec, min_cut, beta, d_cut);
        sample.z = self.z.filter(sample.z, dt_sec, min_cut, beta, d_cut);
        sample
    }
}

static CHANNELS: Mutex<[SensorChannelFilter; MAX_SENSOR_TYPES]> =
    Mutex::new([SensorChannelFilter::new(); MAX_SENSOR_TYPES]);

#[no_mangle]
pub extern "C" fn ml_on_event(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    let Some((channel, pts_us, body)) = decode_event(input) else {
        return 0;
    };
    if channel != "sensor" || body.len() != SENSOR_WIRE_LEN {
        return 0;
    }
    let Some(sample) = SensorSample::decode(body) else {
        return 0;
    };
    let slot = (sample.sensor_type as usize) % MAX_SENSOR_TYPES;
    let filtered = CHANNELS.lock().unwrap_or_else(|e| e.into_inner())[slot].filter(sample);
    let encoded = encode_event(channel, pts_us, &filtered.encode());
    return_bytes(&encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolates_all_sensor_types_independently() {
        let mut bank = [SensorChannelFilter::new(); MAX_SENSOR_TYPES];
        for &stype in &[1u8, 2, 4, 5, 6, 8] {
            let mut acc_out = 0.0;
            for i in 0..20 {
                let s = SensorSample {
                    sensor_type: stype,
                    seq: i,
                    client_ts_ns: (i as u64 + 1) * 20_000_000,
                    x: 10.0 + if i % 2 == 0 { 1.5 } else { -1.5 },
                    y: 0.0,
                    z: 9.8,
                };
                acc_out = bank[stype as usize].filter(s).x;
            }
            assert!((acc_out - 10.0).abs() < 1.0, "sensor_type {stype} smoothed: {acc_out}");
        }
    }
}

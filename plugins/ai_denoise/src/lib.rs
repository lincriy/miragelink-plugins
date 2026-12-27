//! Official MirageLink Audio DSP Plugin: `ai_denoise`
//!
//! Real-time low-latency vocal denoiser designed for phone-as-PC-mic & meetings:
//! 1. 2nd-order Butterworth 110 Hz high-pass filter (removes AC / PC fan / desk rumble).
//! 2. Adaptive noise-floor tracker with smooth-knee expander gate (suppresses hiss in pauses).
//! 3. Fast transient peak limiter (tames sharp mechanical keyboard clicks).

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{return_bytes, slice_from_raw, soft_clip, Biquad, AUDIO_HEADER_LEN};
use std::sync::Mutex;

struct DenoiseState {
    // 110 Hz 2nd-order Butterworth HPF @ 48 kHz
    hpf: Biquad,
    env: f32,
    noise_floor: f32,
    gate_gain: f32,
    prev_sample: f32,
}

impl DenoiseState {
    const fn new() -> Self {
        Self {
            hpf: Biquad::new(0.98987, -1.97974, 0.98987, -1.97964, 0.97984),
            env: 0.0,
            noise_floor: 0.012,
            gate_gain: 1.0,
            prev_sample: 0.0,
        }
    }

    fn process_sample(&mut self, raw: f32) -> f32 {
        // 1. Remove sub-110 Hz fan hum & desk vibration
        let x = self.hpf.process(raw);
        let a = x.abs();

        // 2. Track speech envelope vs slow noise-floor estimate
        let env_coeff = if a > self.env { 0.24 } else { 0.018 };
        self.env += env_coeff * (a - self.env);

        if a < self.noise_floor {
            self.noise_floor += 0.02 * (a - self.noise_floor);
        } else if self.env < self.noise_floor * 2.2 {
            self.noise_floor += 0.0008 * (a - self.noise_floor);
        }
        self.noise_floor = self.noise_floor.clamp(0.004, 0.065);

        // 3. Smooth-knee spectral gate
        let open_thresh = (self.noise_floor * 2.6).max(0.022);
        let target_gate = if self.env >= open_thresh {
            1.0
        } else {
            let ratio = (self.env / open_thresh).clamp(0.0, 1.0);
            0.05 + 0.95 * ratio * ratio * (3.0 - 2.0 * ratio)
        };
        let gate_coeff = if target_gate > self.gate_gain { 0.30 } else { 0.035 };
        self.gate_gain += gate_coeff * (target_gate - self.gate_gain);

        // 4. Slew-rate transient tamer (attenuates crisp keyboard keycap spikes)
        let delta = x - self.prev_sample;
        let tamed = if delta.abs() > 0.22 && self.env < 0.09 {
            self.prev_sample + delta * 0.35
        } else {
            x
        };
        self.prev_sample = tamed;

        soft_clip(tamed * self.gate_gain)
    }
}

static STATE: Mutex<DenoiseState> = Mutex::new(DenoiseState::new());

pub fn process_frame_bytes(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() <= AUDIO_HEADER_LEN || (input.len() - AUDIO_HEADER_LEN) % 4 != 0 {
        return None;
    }
    let mut out = input.to_vec();
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    for chunk in out[AUDIO_HEADER_LEN..].chunks_exact_mut(4) {
        let s = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let cleaned = state.process_sample(if s.is_finite() { s } else { 0.0 });
        chunk.copy_from_slice(&cleaned.to_le_bytes());
    }
    Some(out)
}

#[no_mangle]
pub extern "C" fn ml_on_audio_pcm(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    match process_frame_bytes(input) {
        Some(out) => return_bytes(&out),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_low_level_fan_noise_and_preserves_speech() {
        let mut st = DenoiseState::new();
        let mut noise_energy = 0.0_f32;
        for i in 0..480 {
            let hum = 0.015 * (2.0 * core::f32::consts::PI * 60.0 * i as f32 / 48_000.0).sin();
            let y = st.process_sample(hum);
            if i > 120 {
                noise_energy += y * y;
            }
        }
        assert!(noise_energy < 0.01, "60Hz fan hum should be heavily suppressed: {noise_energy}");

        let mut speech_peak = 0.0_f32;
        for i in 0..480 {
            let v = 0.45 * (2.0 * core::f32::consts::PI * 320.0 * i as f32 / 48_000.0).sin();
            speech_peak = speech_peak.max(st.process_sample(v).abs());
        }
        assert!(speech_peak > 0.35, "320Hz vocal tone should pass cleanly: {speech_peak}");
    }
}

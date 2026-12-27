//! Official MirageLink Audio DSP Plugin: `voice_tune`
//!
//! Broadcast-style low-latency vocal tone shaper:
//! 1. Sub-85 Hz rumble filter.
//! 2. Warm low-shelf boost (+3.2 dB @ 180 Hz) for radio-grade chest resonance.
//! 3. Subtle presence air peak (+2.4 dB @ 3.2 kHz) for speech intelligibility.
//! 4. Analog-style soft-clipper preventing harsh digital overs.

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{return_bytes, slice_from_raw, soft_clip, Biquad, AUDIO_HEADER_LEN};
use std::sync::Mutex;

struct VoiceTuneState {
    hpf: Biquad,
    warm_shelf: Biquad,
    presence_peak: Biquad,
    comp_env: f32,
}

impl VoiceTuneState {
    const fn new() -> Self {
        Self {
            // 85 Hz HPF @ 48 kHz
            hpf: Biquad::new(0.99217, -1.98434, 0.99217, -1.98428, 0.98440),
            // +3.0 dB low shelf @ 200 Hz, 48 kHz
            warm_shelf: Biquad::new(1.0068, -1.9692, 0.9633, -1.9720, 0.9729),
            // +2.4 dB peaking EQ @ 3.2 kHz, Q=1.1, 48 kHz
            presence_peak: Biquad::new(1.0531, -1.6820, 0.7798, -1.6820, 0.8329),
            comp_env: 0.0,
        }
    }

    fn process_sample(&mut self, raw: f32) -> f32 {
        let mut x = self.hpf.process(raw);
        x = self.warm_shelf.process(x);
        x = self.presence_peak.process(x);

        // Gentle broadcast 2.5:1 vocal leveler
        let a = x.abs();
        let coeff = if a > self.comp_env { 0.12 } else { 0.008 };
        self.comp_env += coeff * (a - self.comp_env);
        let gain = if self.comp_env > 0.28 {
            let over = self.comp_env / 0.28;
            1.0 / (1.0 + 0.6 * (over - 1.0))
        } else {
            1.08
        };
        soft_clip(x * gain)
    }
}

static STATE: Mutex<VoiceTuneState> = Mutex::new(VoiceTuneState::new());

#[no_mangle]
pub extern "C" fn ml_on_audio_pcm(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    if input.len() <= AUDIO_HEADER_LEN || (input.len() - AUDIO_HEADER_LEN) % 4 != 0 {
        return 0;
    }
    let mut out = input.to_vec();
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    for chunk in out[AUDIO_HEADER_LEN..].chunks_exact_mut(4) {
        let s = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let y = st.process_sample(if s.is_finite() { s } else { 0.0 });
        chunk.copy_from_slice(&y.to_le_bytes());
    }
    return_bytes(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_tune_stays_bounded_and_finite() {
        let mut st = VoiceTuneState::new();
        for i in 0..960 {
            let s = 0.85 * (2.0 * core::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin();
            let y = st.process_sample(s);
            assert!(y.is_finite() && y.abs() <= 1.0);
        }
    }
}

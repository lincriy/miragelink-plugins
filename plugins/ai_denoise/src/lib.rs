pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{return_bytes, slice_from_raw, AUDIO_HEADER_LEN};
use std::sync::atomic::{AtomicU32, Ordering};

static ENV_BITS: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn ml_on_audio_pcm(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    if input.len() <= AUDIO_HEADER_LEN || (input.len() - AUDIO_HEADER_LEN) % 4 != 0 {
        return 0;
    }
    let mut out = input.to_vec();
    let mut env = f32::from_bits(ENV_BITS.load(Ordering::Relaxed));
    let threshold = 0.028_f32;
    let floor_gain = 0.08_f32;
    let attack = 0.28_f32;
    let release = 0.04_f32;

    for chunk in out[AUDIO_HEADER_LEN..].chunks_exact_mut(4) {
        let s = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let a = s.abs();
        let coeff = if a > env { attack } else { release };
        env = env + coeff * (a - env);
        let gate = if env >= threshold {
            1.0
        } else {
            let ratio = (env / threshold).clamp(0.0, 1.0);
            floor_gain + (1.0 - floor_gain) * ratio * ratio
        };
        let cleaned = (s * gate).clamp(-1.0, 1.0);
        chunk.copy_from_slice(&cleaned.to_le_bytes());
    }
    ENV_BITS.store(env.to_bits(), Ordering::Relaxed);
    return_bytes(&out)
}

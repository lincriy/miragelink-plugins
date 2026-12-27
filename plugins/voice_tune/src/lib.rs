pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{return_bytes, slice_from_raw, AUDIO_HEADER_LEN};
use std::sync::atomic::{AtomicU32, Ordering};

static PREV_SAMPLE_BITS: AtomicU32 = AtomicU32::new(0);
static LP_STATE_BITS: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn ml_on_audio_pcm(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    if input.len() <= AUDIO_HEADER_LEN || (input.len() - AUDIO_HEADER_LEN) % 4 != 0 {
        return 0;
    }
    let mut out = input.to_vec();
    let mut prev = f32::from_bits(PREV_SAMPLE_BITS.load(Ordering::Relaxed));
    let mut lp = f32::from_bits(LP_STATE_BITS.load(Ordering::Relaxed));

    // Subtle vocal warmth + presence tilt (low-latency single-pole shelf).
    for chunk in out[AUDIO_HEADER_LEN..].chunks_exact_mut(4) {
        let x = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        lp += 0.14 * (x - lp);
        let hp = x - prev;
        prev = x;
        let shaped = (0.78 * x + 0.30 * lp + 0.12 * hp).clamp(-1.0, 1.0);
        chunk.copy_from_slice(&shaped.to_le_bytes());
    }
    PREV_SAMPLE_BITS.store(prev.to_bits(), Ordering::Relaxed);
    LP_STATE_BITS.store(lp.to_bits(), Ordering::Relaxed);
    return_bytes(&out)
}

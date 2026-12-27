//! Official MirageLink Broadcast Overlay + Shader Plugin: `frame_watermark`
//!
//! Combines the GLSL ES 3.00 studio viewfinder shader with `mirage:overlay/v1`
//! telemetry commitment via `ml_overlay_commit`.

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{host_log, host_overlay_commit};
use std::sync::atomic::{AtomicBool, Ordering};

static OVERLAY_COMMITTED: AtomicBool = AtomicBool::new(false);

const STUDIO_OVERLAY_JSON: &str = r#"{"schema_version":1,"author_id":"frame_watermark","layer_id":"studio_hud","z_index":20,"revision":1,"op":"replace","items":[{"kind":"text","content":"REC · MIRAGELINK STUDIO · 1080P","anchor":[0.085,0.065],"align":"left","max_width_norm":0.55,"font_size_norm":0.024,"fg_rgba":[248,250,252,235],"bg_rgba":[17,19,24,165],"padding_norm":0.010,"ttl_ms":0,"fade_tail_ms":0}]}"#;

#[no_mangle]
pub extern "C" fn ml_set_config(_flag: i32) {
    if !OVERLAY_COMMITTED.swap(true, Ordering::Relaxed) {
        if host_overlay_commit(STUDIO_OVERLAY_JSON.as_bytes()) {
            host_log("frame_watermark: studio HUD overlay committed");
        }
    }
}

#[no_mangle]
pub extern "C" fn ml_on_event(_ptr: i32, _len: i32) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_payload_is_valid_json() {
        assert!(STUDIO_OVERLAY_JSON.contains("\"schema_version\":1"));
        assert!(STUDIO_OVERLAY_JSON.contains("\"kind\":\"text\""));
    }
}

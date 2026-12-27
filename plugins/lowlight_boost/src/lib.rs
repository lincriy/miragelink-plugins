pub use mlplug_sdk::{ml_alloc, ml_dealloc};

#[no_mangle]
pub extern "C" fn ml_on_event(_ptr: i32, _len: i32) -> i64 {
    0
}

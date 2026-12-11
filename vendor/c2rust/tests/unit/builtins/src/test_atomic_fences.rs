use crate::atomic_fences::rust_atomic_fences;
use std::ffi::c_int;

#[link(name = "test")]
extern "C" {
    fn atomic_fences(order: c_int) -> c_int;
}

#[test]
fn fence_order_is_evaluated_once() {
    for order in 0..=5 {
        let c = unsafe { atomic_fences(order) };
        let rust = unsafe { rust_atomic_fences(order) };
        assert_eq!(c, 2);
        assert_eq!(rust, c);
    }
}

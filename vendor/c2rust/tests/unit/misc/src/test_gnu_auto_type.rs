use crate::gnu_auto_type::rust_min_uint;
use std::ffi::c_uint;

#[link(name = "test")]
extern "C" {
    fn min_uint(a: c_uint, b: c_uint) -> c_uint;
}

#[test]
fn deduced_unsigned_type() {
    for (a, b) in [(3, 5), (5, 3), (0, c_uint::MAX)] {
        assert_eq!(unsafe { rust_min_uint(a, b) }, unsafe { min_uint(a, b) });
    }
}

use crate::types_compatible::rust_same_kind;
use std::ffi::c_int;

#[link(name = "test")]
extern "C" {
    fn same_kind() -> c_int;
}

#[test]
fn compares_c_types_at_compile_time() {
    let c = unsafe { same_kind() };
    assert_eq!(c, 1);
    assert_eq!(unsafe { rust_same_kind() }, c);
}

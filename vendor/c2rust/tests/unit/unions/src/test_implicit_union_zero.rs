//! feature_raw_ref_op

use crate::implicit_union_zero::rust_implicit_union_zero;

#[link(name = "test")]
extern "C" {
    fn implicit_union_zero(value: u8, out: *mut u64);
}

#[test]
pub fn test_omitted_union_in_zero_initialized_aggregate() {
    // A runtime result alone can pass by chance if the stack happens to be zero.
    let generated = include_str!("implicit_union_zero.rs");
    assert_eq!(generated.matches("transmute").count(), 2);

    let mut native = [u64::MAX; 2];
    let mut translated = [u64::MAX; 2];
    unsafe {
        implicit_union_zero(3, native.as_mut_ptr());
        rust_implicit_union_zero(3, translated.as_mut_ptr());
    }
    assert_eq!(native[1], 0);
    assert_eq!(native, translated);
}

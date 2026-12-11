fn main() {
    assert_eq!(unsafe { translated::no_std_intrinsics() }, 0);
}

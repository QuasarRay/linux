fn main() {
    // All storage here consists of integral byte arrays, for which zero is valid.
    let mut value: bitfield_probe::flags = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { forward_enum::enum_probe() }, 3);
    assert_eq!(unsafe { bitfield_probe::bitfield_probe(&mut value) }, 25);
    assert_eq!(std::mem::size_of_val(&value), 4);
    assert_eq!(value.first(), 6);
    assert_eq!(value.second(), 19);
    assert_eq!(unsafe { *(&raw const value).cast::<u8>() }, 158);
}

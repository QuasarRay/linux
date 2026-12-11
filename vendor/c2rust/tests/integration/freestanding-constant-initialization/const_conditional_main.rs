fn main() {
    let values = unsafe {
        [
            translated::lookup(0),
            translated::lookup(1),
            translated::lookup(2),
            translated::lookup(3),
        ]
    };
    assert_eq!(values, [25, 26, -1, 51]);
}

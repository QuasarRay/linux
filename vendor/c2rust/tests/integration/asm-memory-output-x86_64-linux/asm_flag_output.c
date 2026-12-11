__attribute__((noinline)) _Bool test_bit(const unsigned long *bits, unsigned long index) {
    _Bool present;
    asm("btq %2,%1" : "=@ccc" (present) : "m" (*bits), "Ir" (index));
    return present;
}
__attribute__((noinline)) unsigned long decrement_to_zero(unsigned long *counter) {
    unsigned long zero;
    asm("decq %1" : "=@cce" (zero), "+m" (*counter));
    return zero;
}
int main(void) {
    unsigned long bits[2] = {0, 1UL << 9};
    unsigned long count = 2;
    return !test_bit(bits, 73) || test_bit(bits, 74) ||
           decrement_to_zero(&count) != 0 || count != 1 ||
           decrement_to_zero(&count) != 1 || count != 0;
}

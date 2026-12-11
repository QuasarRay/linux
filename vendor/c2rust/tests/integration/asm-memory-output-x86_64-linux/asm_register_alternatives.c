__attribute__((noinline)) void clear_bit(unsigned long *bits, unsigned long index) {
    asm volatile("btrq %1,%0" : "+m" (*bits) : "Ir" (index) : "cc");
}
__attribute__((noinline)) void add_value(unsigned long *value, unsigned long increment) {
    asm("addq %1,%0" : "+m" (*value) : "re" (increment) : "cc");
}
__attribute__((noinline)) unsigned long subtract_value(unsigned long value, unsigned long decrement) {
    asm("subq %1,%0" : "+r" (value) : "er" (decrement) : "cc");
    return value;
}
int main(void) {
    unsigned long bits[2] = {~0UL, ~0UL};
    unsigned long count = 3;
    clear_bit(bits, 73);
    add_value(&count, 0x123456789UL);
    return bits[0] != ~0UL || bits[1] != (~0UL ^ (1UL << 9)) ||
           count != 0x12345678cUL || subtract_value(count, 0x123456789UL) != 3;
}

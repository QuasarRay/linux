void store_value(unsigned int *dst, unsigned int value) {
    asm volatile("str %w1, %0" : "=Q" (*dst) : "rZ" (value));
}

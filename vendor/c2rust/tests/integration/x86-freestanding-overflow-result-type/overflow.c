static unsigned int calls;

static int sample(int value) {
    ++calls;
    return value;
}

unsigned int signed_output(unsigned long long first, int rhs, int *out) {
    calls = 0;
    unsigned int flags = __builtin_add_overflow(first, sample(rhs), &out[0]);
    flags |= (unsigned int)__builtin_sub_overflow(sample(rhs), first, &out[1]) << 1;
    flags |= (unsigned int)__builtin_mul_overflow(first, sample(rhs), &out[2]) << 2;
    return flags | (calls << 3);
}

unsigned int unsigned_product(unsigned long long a, unsigned long long b, long long *out) {
    return __builtin_mul_overflow(a, b, out);
}

unsigned int narrow_signed_product(unsigned int a, unsigned int b, int *out) {
    return __builtin_mul_overflow(a, b, out);
}

unsigned int unsigned_output(int a, int b, unsigned char *out) {
    return __builtin_add_overflow(a, b, out);
}

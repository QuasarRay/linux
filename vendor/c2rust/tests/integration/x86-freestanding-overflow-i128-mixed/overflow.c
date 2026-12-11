typedef __int128 s128;
typedef unsigned __int128 u128;
static unsigned int calls;

static s128 sample(s128 value) {
    ++calls;
    return value;
}

unsigned int signed_wide(s128 a, u128 b, s128 *out) {
    calls = 0;
    unsigned int flags = __builtin_add_overflow(sample(a), b, &out[0]);
    flags |= (unsigned int)__builtin_sub_overflow(sample(a), b, &out[1]) << 1;
    flags |= (unsigned int)__builtin_mul_overflow(sample(a), b, &out[2]) << 2;
    return flags | (calls << 3);
}

unsigned int unsigned_wide(s128 a, s128 b, u128 *out) {
    unsigned int flags = __builtin_add_overflow(a, b, &out[0]);
    flags |= (unsigned int)__builtin_sub_overflow(a, b, &out[1]) << 1;
    return flags;
}

unsigned int narrow_wide(s128 a, s128 b, long long *out) {
    return __builtin_mul_overflow(a, b, out);
}

unsigned int wide_destination(long long a, unsigned long long b, u128 *out) {
    return __builtin_add_overflow(a, b, out);
}

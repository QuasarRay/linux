typedef unsigned __int128 wide;
typedef unsigned long long narrow;
static unsigned int calls;

static wide sample(wide v) {
    ++calls;
    return v;
}

unsigned int narrow_u128(wide lhs, wide rhs, narrow *out) {
    calls = 0;
    unsigned int flags = __builtin_add_overflow(sample(lhs), rhs, &out[0]);
    flags |= (unsigned int)__builtin_sub_overflow(lhs, sample(rhs), &out[1]) << 1;
    flags |= (unsigned int)__builtin_mul_overflow(sample(lhs), rhs, &out[2]) << 2;
    return flags | (calls << 3);
}

unsigned int add_mixed_u128(wide lhs, narrow rhs, narrow *out) {
    return __builtin_add_overflow(lhs, rhs, out);
}

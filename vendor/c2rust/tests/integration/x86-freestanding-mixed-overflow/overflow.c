typedef unsigned long long wide;
typedef unsigned int digit;
static unsigned int calls;

static digit get_digit(digit value) {
    ++calls;
    return value;
}

unsigned int mixed_arithmetic(wide lhs, digit rhs, wide *out) {
    calls = 0;
    unsigned int flags = __builtin_mul_overflow(lhs, get_digit(rhs), &out[0]);
    flags |= (unsigned int)__builtin_add_overflow(get_digit(rhs), lhs, &out[1]) << 1;
    flags |= (unsigned int)__builtin_sub_overflow(get_digit(rhs), lhs, &out[2]) << 2;
    return flags | (calls << 3);
}

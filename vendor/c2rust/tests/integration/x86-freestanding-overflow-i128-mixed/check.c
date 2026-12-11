typedef __int128 s128;
typedef unsigned __int128 u128;
extern unsigned int signed_wide(s128 a, u128 b, s128 *out);
extern unsigned int unsigned_wide(s128 a, s128 b, u128 *out);
extern unsigned int narrow_wide(s128 a, s128 b, long long *out);
extern unsigned int wide_destination(long long a, unsigned long long b, u128 *out);

static int matches_native(s128 a, u128 b)
{
    s128 expected[3], actual[3];
    unsigned int flags = __builtin_add_overflow(a, b, &expected[0]);
    flags |= (unsigned int)__builtin_sub_overflow(a, b, &expected[1]) << 1;
    flags |= (unsigned int)__builtin_mul_overflow(a, b, &expected[2]) << 2;
    return signed_wide(a, b, actual) == (flags | (3U << 3)) &&
        actual[0] == expected[0] && actual[1] == expected[1] && actual[2] == expected[2];
}

static unsigned long long sample_bits(unsigned long long *state)
{
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    return *state;
}

int main(void) {
    const u128 high = (u128)1 << 127;
    const s128 max = (s128)(high - 1);
    const s128 min = -max - 1;
    s128 signed_result[3];
    u128 unsigned_result[2];
    long long narrow;
    if (signed_wide(min, high, signed_result) != 30 ||
        signed_result[0] != 0 || signed_result[1] != 0 || signed_result[2] != 0)
        return 1;
    if (signed_wide(-1, high, signed_result) != 26 ||
        signed_result[0] != max || signed_result[1] != max || signed_result[2] != min)
        return 2;
    if (signed_wide(max, ~(u128)0, signed_result) != 29 ||
        signed_result[0] != max-1 || signed_result[1] != (s128)high || signed_result[2] != -max)
        return 3;
    if (unsigned_wide(min, min, unsigned_result) != 1 ||
        unsigned_result[0] != 0 || unsigned_result[1] != 0)
        return 4;
    if (unsigned_wide(max, min, unsigned_result) != 1 ||
        unsigned_result[0] != ~(u128)0 || unsigned_result[1] != ~(u128)0)
        return 5;
    if (!narrow_wide(min, -1, &narrow) || narrow != 0)
        return 6;
    if (narrow_wide(-7, 5, &narrow) || narrow != -35)
        return 7;
    if (!wide_destination(-2, 1, unsigned_result) || unsigned_result[0] != ~(u128)0)
        return 8;
    if (wide_destination(-2, 3, unsigned_result) || unsigned_result[0] != 1)
        return 9;
    const u128 edges[] = {0, 1, 2, high - 1, high, high + 1, ~(u128)0};
    for (unsigned int i = 0; i < sizeof(edges) / sizeof(edges[0]); ++i)
        for (unsigned int j = 0; j < sizeof(edges) / sizeof(edges[0]); ++j)
            if (!matches_native((s128)edges[i], edges[j]))
                return 10;

    unsigned long long state = 0x87654321a5a55a5aULL;
    for (unsigned int i = 0; i < 1024; ++i) {
        u128 a = (u128)sample_bits(&state) << 64;
        a |= sample_bits(&state);
        u128 b = (u128)sample_bits(&state) << 64;
        b |= sample_bits(&state);
        if (!matches_native((s128)a, b))
            return 11;
    }
    return 0;
}

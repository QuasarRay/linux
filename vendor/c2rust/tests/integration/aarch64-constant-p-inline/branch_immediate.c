static int changes;

static __attribute__((noinline)) int changes_state(void)
{
    return ++changes;
}

static __attribute__((always_inline)) inline int
require_constant(const int input)
{
    extern void not_proven_constant(void);
    if (!__builtin_constant_p(input))
        not_proven_constant();
    return input + 1;
}

int branch_test(unsigned input)
{
    if (__builtin_constant_p(changes_state()) || changes)
        return -1;
    if (!__builtin_constant_p(1U << 12))
        return -2;
    return input == 17 ? require_constant(40) : 23;
}

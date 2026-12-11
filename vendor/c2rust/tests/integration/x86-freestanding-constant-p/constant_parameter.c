enum frequency { normal, likely };
static int calls;
static volatile unsigned volatile_input;

static __attribute__((noinline)) int effect(void)
{
    return ++calls;
}

static __attribute__((always_inline)) inline int
require_constant(const enum frequency value)
{
    extern void not_proven_constant(void);
    if (!__builtin_constant_p(value))
        not_proven_constant();
    return value == likely ? 27 : 14;
}

static __attribute__((always_inline)) inline int
forward(const enum frequency value)
{
    return require_constant(value);
}

__attribute__((noinline)) int runtime_operand(unsigned input)
{
    return __builtin_constant_p(input);
}

int test_constant_parameter(unsigned input)
{
    if (__builtin_constant_p(effect()) || calls)
        return -1;
    if (__builtin_constant_p(volatile_input))
        return -2;
    return input == 7 ? forward(likely) : forward(normal);
}

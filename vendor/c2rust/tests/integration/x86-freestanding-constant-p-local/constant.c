extern void invalid_constant_case(void)
    __attribute__((error("known positive local must fold"), noreturn));

int positive_local(unsigned other) {
    int value = 1;
    if (!(__builtin_constant_p((long long)value >= 0) && (long long)value >= 0))
        invalid_constant_case();
    return (unsigned)value > other;
}

int nested_local(int input) {
    return ({
        __auto_type value = (1);
        __auto_type other = (input);
        int known = 0;
        do {
            if (sizeof(value) == sizeof(typeof(value)))
                known = __builtin_constant_p((long long)value >= 0);
        } while (0);
        known + other;
    });
}

int reassigned_local(int input) {
    int value = 1;
    value = input;
    return __builtin_constant_p((long long)value >= 0);
}

extern void change(int *);

int escaped_local(void) {
    int value = 1;
    change(&value);
    return __builtin_constant_p((long long)value >= 0);
}

int uninitialized_local(void) {
    int value;
    return __builtin_constant_p((long long)value >= 0);
}

int volatile_local(void) {
    volatile int value = 1;
    return __builtin_constant_p((long long)value >= 0);
}

int never_evaluated(unsigned *calls) {
    return __builtin_constant_p((*calls)++ == 1);
}

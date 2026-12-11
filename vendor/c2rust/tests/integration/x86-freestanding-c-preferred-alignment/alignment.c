static unsigned long long wide __attribute__((aligned(32)));
static unsigned int calls;

static unsigned long long *next(void) {
    ++calls;
    return &wide;
}

unsigned long long alignment_summary(void) {
    return (__alignof__(unsigned long long) << 16)
        | (__alignof__(wide) << 8)
        | (__alignof__(*next()) << 1)
        | calls;
}

static unsigned trace;

static void record(unsigned digit) {
    trace = 10 * trace + digit;
}

static void cleanup(const unsigned *value) {
    record(*value);
}

unsigned cleanup_continue(unsigned skip) {
    trace = 0;
    for (unsigned i = 0; i < 3; ++i) {
        unsigned guard __attribute__((cleanup(cleanup))) = i + 1;
        if (i < skip)
            continue;
        record(8);
    }
    return trace;
}

unsigned cleanup_break(unsigned stop) {
    trace = 0;
    for (unsigned i = 0; i < 3; ++i) {
        unsigned guard __attribute__((cleanup(cleanup))) = i + 1;
        if (i == stop)
            break;
        record(8);
    }
    record(9);
    return trace;
}

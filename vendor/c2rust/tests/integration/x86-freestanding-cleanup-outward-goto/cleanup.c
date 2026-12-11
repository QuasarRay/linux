static unsigned trace;

static void record(unsigned digit) {
    trace = 10 * trace + digit;
}

static void cleanup(const unsigned *value) {
    record(*value);
}

unsigned cleanup_trace(void) {
    return trace;
}

unsigned cleanup_outward(int mode) {
    trace = 0;
    {
        unsigned outer __attribute__((cleanup(cleanup))) = 1;
        {
            unsigned inner __attribute__((cleanup(cleanup))) = 2;
            if (mode == 1)
                goto done;
            if (mode == -1)
                goto done;
            if (mode == 2) {
                record(7);
                return 2;
            }
            record(3);
        }
        record(4);
    }
    record(5);
done:
    record(6);
    return 0;
}

unsigned cleanup_retry(unsigned count) {
    trace = 0;
again:
    {
        unsigned guard __attribute__((cleanup(cleanup))) = count;
        if (count > 1) {
            --count;
            goto again;
        }
        record(9);
    }
    return trace;
}

unsigned cleanup_loop(unsigned stop) {
    trace = 0;
    for (unsigned guard __attribute__((cleanup(cleanup))) = 8, i = 0; i < 3; ++i) {
        record(i + 1);
        if (i == stop)
            goto done;
    }
    record(9);
done:
    return trace;
}

unsigned cleanup_one_way(void) {
    trace = 0;
    {
        unsigned guard __attribute__((cleanup(cleanup))) = 7;
        goto out;
    }
out:
    return trace;
}

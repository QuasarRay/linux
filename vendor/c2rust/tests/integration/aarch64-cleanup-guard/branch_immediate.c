struct guard {
    int *trace;
    int digit;
};

static void record_cleanup(struct guard *guard)
{
    *guard->trace = *guard->trace * 10 + guard->digit;
}

static int choose(int *trace, unsigned mode)
{
    {
        struct guard a __attribute__((cleanup(record_cleanup))) = { trace, 2 };
        struct guard b __attribute__((cleanup(record_cleanup))) = { trace, 3 };
        if (mode)
            return 7;
        a.digit = 4;
    }
    *trace = *trace * 10 + 5;
    return 8;
}

static int choose_loop(unsigned stop)
{
    int trace = 0;
    unsigned i = 0;
    for (struct guard g __attribute__((cleanup(record_cleanup))) = { &trace, 6 };
         i < 2; ++i) {
        if (stop)
            break;
        continue;
    }
    return trace * 10 + 9;
}

static int choose_labeled_loop(void)
{
    int trace = 0;
    for (struct guard g __attribute__((cleanup(record_cleanup))) = { &trace, 7 };
         1; ({ goto done; })) {
        if (0) {
done:
            break;
        } else {
            trace = 5;
        }
    }
    return trace;
}

int branch_test(unsigned input)
{
    int trace = 0;
    if (choose_loop(input == 17) != 69 || choose_labeled_loop() != 57)
        return -2;
    int answer = choose(&trace, input == 17);
    if (input == 17)
        return answer == 7 && trace == 32 ? 41 : -1;
    return answer == 8 && trace == 345 ? 23 : -1;
}

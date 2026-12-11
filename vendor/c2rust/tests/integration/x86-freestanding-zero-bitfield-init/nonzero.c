struct flags {
    unsigned int ready : 1;
    unsigned int count : 5;
    int payload;
};

static struct flags set_value = { .ready = 1, .count = 9, .payload = 27 };

int observe_nonzero_flags(void)
{
    return set_value.ready + set_value.count + set_value.payload;
}

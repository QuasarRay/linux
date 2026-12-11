struct flags {
    unsigned int ready : 1;
    unsigned int count : 5;
    int payload;
};

static struct flags default_flags = { .payload = 27 };
static struct flags explicit_zeros = { .ready = 0, .count = 0, .payload = 42 };

int inspect_flags(void)
{
    return default_flags.payload + explicit_zeros.payload +
           default_flags.ready + default_flags.count + explicit_zeros.ready + explicit_zeros.count;
}

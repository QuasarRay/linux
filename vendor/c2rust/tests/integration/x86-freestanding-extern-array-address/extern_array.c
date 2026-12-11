extern const int values[];

struct limits {
    const void *min;
    const void *max;
};

static const struct limits bounds[] = {
    { &values[2], &values[5] }
};

const struct limits *get_bounds(void)
{
    return bounds;
}

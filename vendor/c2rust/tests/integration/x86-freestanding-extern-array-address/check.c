struct limits { const void *min, *max; };
const int values[] = { -19, 3, 5, 7, 9, 11 };
extern const struct limits *get_bounds(void);

int main(void)
{
    const struct limits *b = get_bounds();
    return b->min != &values[2] || b->max != &values[5] ||
        *(const int *)b->min != 5 || *(const int *)b->max != 11;
}

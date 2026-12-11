typedef __SIZE_TYPE__ size_type;
extern int compare_bytes(const unsigned char *, const unsigned char *, size_type);
extern size_type compare_discarded(const unsigned char *, const unsigned char *,
                                   size_type, size_type *);

/* A freestanding consumer, not a Rust libc crate, supplies this symbol. */
int memcmp(const void *x, const void *y, size_type len)
{
    const unsigned char *left = x, *right = y;
    for (size_type i = 0; i < len; ++i)
        if (left[i] != right[i])
            return (int)left[i] - (int)right[i];
    return 0;
}

int main(void)
{
    const unsigned char low[] = {17, 127, 254};
    const unsigned char high[] = {17, 128, 1};
    size_type calls = 0;
    if (compare_bytes(low, high, 1) != 0 ||
        compare_bytes(low, high, 2) >= 0 ||
        compare_bytes(high, low, 3) <= 0 ||
        compare_bytes(low, low, 3) != 0 ||
        compare_bytes(low + 3, high + 3, 0) != 0)
        return 1;
    if (compare_discarded(low, high, 2, &calls) != 1 || calls != 1)
        return 2;
    return 0;
}

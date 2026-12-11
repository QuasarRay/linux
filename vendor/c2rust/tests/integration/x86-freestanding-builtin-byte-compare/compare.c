typedef __SIZE_TYPE__ size_type;

/* Same builtin and ABI as the Linux fortified memcmp implementation. */
int compare_bytes(const unsigned char *left, const unsigned char *right, size_type len)
{
    return __builtin_memcmp(left, right, len);
}

size_type compare_discarded(const unsigned char *left, const unsigned char *right,
                            size_type len, size_type *calls)
{
    (void)__builtin_memcmp(left, right, len + (*calls)++);
    return *calls;
}

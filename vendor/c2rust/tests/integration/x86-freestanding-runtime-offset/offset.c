typedef __SIZE_TYPE__ usize;

struct inner {
    unsigned short prefix;
    unsigned short values[5];
};

struct __attribute__((packed)) row {
    char lead;
    struct inner entries[3];
};

usize nested_offset(unsigned row, unsigned value, unsigned *calls)
{
    usize result = __builtin_offsetof(struct row, entries[row++].values[value++]);
    *calls = (row << 8) | value;
    return result;
}

usize ignored_offset(unsigned *calls)
{
    (void)__builtin_offsetof(struct row, entries[(*calls)++].values[1]);
    return *calls;
}

typedef __SIZE_TYPE__ size_type;

static unsigned int hits[3];

static unsigned char *destination(unsigned char *p)
{
    ++hits[0];
    return p;
}

static int fill_byte(int value)
{
    ++hits[1];
    return value;
}

static size_type byte_count(size_type value)
{
    ++hits[2];
    return value;
}

int byte_fill(unsigned char *p, int value, size_type count)
{
    void *result = __builtin_memset(destination(p), fill_byte(value), byte_count(count));
    return (result == p) + (hits[0] == hits[1] && hits[1] == hits[2] ? hits[0] : 100);
}

void fill_without_result(unsigned char *p)
{
    __builtin_memset(p, 0x156, 2);
}

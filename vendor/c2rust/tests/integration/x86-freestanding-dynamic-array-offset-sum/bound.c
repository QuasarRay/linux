typedef __SIZE_TYPE__ size_type;

static __attribute__((noinline))
size_type member(const unsigned short *const address
                         __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(address, 1);
}

size_type direct_sum(unsigned int left, unsigned int right)
{
    char bytes[13];
    return left + right <= 13
        ? __builtin_dynamic_object_size(bytes + (left + right), 0) : 0;
}

size_type observed_word_sum(unsigned int index)
{
    unsigned short words[9];
    return 1U + index <= 9 ? member(&words[1U + index]) : 0;
}

size_type direct_min_word_sum(unsigned int left, unsigned int right)
{
    unsigned long words[7];
    return left + right <= 7
        ? __builtin_dynamic_object_size((left + right) + words, 2) : 0;
}
